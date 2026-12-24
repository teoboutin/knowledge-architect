# Correctness review of origin/main..9ae9bd232

Checkout: pool slot 1 at 9ae9bd232, restored clean. git 2.53.0, Linux. Trials are in `x/`
beside this file, made by `lib.sh`. Mutations are in `mut.py`. "Base" is a binary built from
origin/main, since deleted. The owner's messages were copied into my context as background.
I did not see the authoring conversation.

## Conclusion

The three reported failures are repaired as described. Nothing I tried made a verb delete, reset or
hand out a slot that was set aside. Two things should change before merging: the new refusal rejects
the pool's own worktrees at a commit without a manifest (1), and `take` tells other agents to run a
command in a slot whose holder still works (2). Then add the missing lease test (3). A slot whose directory was removed by
hand still blocks much of the pool (4).

## Findings

### 1. Regression, demonstrated: the new refusal rejects slots and feature worktrees of the same repository

`refuse_an_enclosing_project` (crates/cli/src/cli/mod.rs) compares `--show-toplevel` of the working
directory and of the project. A linked worktree has its own top level. Where its commit has no
knowledge-architect.toml, the search goes up to the principal checkout, the tops differ and every pool verb exits 2.

- Trial t2: `take --agent a --at old` (a commit before adoption), then `worktree list` and
  `worktree release <take>` in the slot. Both exit 2. Base exits 0 for both (t2b).
- Trial t2c: `worktree feature fx --at old`, then `worktree list` there: exit 2. Base: 0.

The message is false there: it says "in another one", while both share one repository and one pool.
the-pool-on-disk.md says "ordinary use never meets the refusal", also false.

How someone meets it: a project that recently adopted the tool takes a slot at an older release
to compare behaviour or bisect, and releases from there. It costs a refusal, not data.

The pool belongs to Git's common directory, so comparing `common_dir` matches the subject's own
name and would still refuse the trial repository and a submodule. I did not build that repair.

A submodule with no manifest is now refused too (t7, base 0, now 2). The message is true there and
names the way out. I consider it acceptable.

### 2. Demonstrated: the advice printed to every taker can move a live holder's HEAD

A slot switched to a branch is reported by `take` to whoever takes next: "`git switch --detach`
there makes it usable again and keeps the branch". The warning does not say that the slot is
leased, nor by whom. `prune` treats that case as the holder's to repair and stays silent. `take` does not.

- Trial t3: agent a holds slot 1 on branch `fix` with an edit. Agent b takes, gets the warning and
  runs the command. Agent a then commits. The commit lands on a detached HEAD, `fix` does not have
  it, and the next take after a's release discards it. a had put its work on a branch to keep it.
- Trial t3b: a released with an uncommitted edit on `fix`. After the advised command the next take
  reset the slot and the edit was gone. The release contract allows that, but the advice says only
  that the branch is kept.

How someone meets it: the first half is the incident this commit repairs, an agent that switched
its slot. The second needs an agent that follows a printed repair, which is what it is for.

Naming the holder and leaving the repair to it while leased, and saying that uncommitted
edits go at the next take, would cover both.

### 3. Test gap, demonstrated: nothing protects a working agent's scratch once its slot is set aside

Mutation M5: in `take_holds_a_lease` (pool.rs), `.numbers()` made `.usable`. All tests of git,
history, worktree-pool and testing pass (exit 0). With that binary, trial m5: an agent holds slot 1
on a branch with a report in scratch, and `prune --unused-for 0` printed "removed take" and deleted
the report. The delivered code keeps it (m5b).

This is the answer to question 2 most worth guarding: the new split into usable and unusable makes
the wrong list an easy choice for the next editor. `a_slot_switched_to_a_branch_stops_no_other_slot`
prunes only after both takes are released. A prune before `release_all(&first)` with a check of
the scratch would close it.

Other surviving mutations, each with the same four crates' tests:

| Mutation | What is lost | Weight |
| --- | --- | --- |
| M3 `&&` between the two halves of the undo made `;` | The reason for the one-line undo. The changed test runs the line only where the branch has not moved | Worth a test |
| M2 refresh removed from the printed undo | Undo fails after a file is written again | Worth a test |
| M6 the `Err` arm of `release` for another take's slot | An unreadable slot stops every release | Worth a test, with finding 4 |
| M7 the `Err` arm of `list` | An unreadable slot stops `list` | Same test |
| M8 `prune` also reports a held slot on a branch | Exit 1 instead of 0 | Minor |
| M10 the number reservation no longer asked in `slots` | `verify_owner` still asks for the second marker | No action |

Caught: M1 (forward refresh), M4 (enclosing refusal), M9 (stray scratch), M11 (`unusable` line).
I did not run the other crates' tests against the mutations.

### 4. Demonstrated: a slot deleted by hand while leased still blocks the pool, and the record says otherwise

Trial t1: a take holds slots 1 and 2, then `rm -rf .../slots/1`. Git keeps the locked record.

- `release <take>` exits 2 and releases neither slot. Naming the good slot, `release <take> 2`, works.
- `release --force 1` exits 2: "cannot read the lease".
- `take` exits 2 whenever it needs a new slot. It warns that slot 1 is skipped, then picks number 1
  because its directory is absent, and Git refuses "missing but locked".
- `prune` removes no take directory while this lasts and does not say so. It reports the slot.
- Another take's release succeeds, but its record keeps `released: null`, because the unreadable
  slot counts as held by every take. Trial t6: a take begun ten days ago and released now, then
  `git worktree unlock` and `git worktree prune`, then `prune --unused-for 7`: its report was
  deleted, seven days early. I aged the take by editing its record.

All of this failed at base too, since `slots()` failed first, so it is an incomplete repair except
that the release now succeeds without its time. A slot whose `.git` file is gone behaves the
same for `release` and `release --force` (t8), though `take` works there.

taking-a-slot.md now says of any slot whose registration cannot be verified that "`release` still ends its lease". That holds only for a slot on a branch.
The message gives no way out, unlike the one for a branch.

How someone meets it: freeing disk by deleting a large slot after a session died. It is plausible,
and Git's own message names the repair (`git worktree unlock <path>`, then `git worktree prune`). The smallest
useful change is to print that in the reason, and correct the sentence. Skipping a registered number in `new_slot` would
let `take` go on. More machinery is not justified by what I found.

### 5. False or incomplete statements

- crates/cli/README.md, near line 731, a published page: "the undo they print is two commands".
  Now one line, with a refresh. The history README was updated and this one missed.
- the-tree-changing-rewrites.md: the undo printed "where the update ... fails" is said to be the
  whole line. `replay.rs` prints only the `git update-ref` half there, which is right, as nothing
  was written. The sentence was false before and was edited here. The opening of
  the-printed-undo-overwrites-an-ignored-file.md says the same.
- a-rewrite-killed-...-says-nothing.md: "Running the command again answers that nothing moves". It
  also says first that the working tree is not clean and names the files (i5). The
  repair command works (i4).
- worktree-pool README.md: neither the refusal in another repository nor the `unusable` field of
  `list` and its JSON is mentioned. `prune` "skipped and reported" is untrue for a held slot on a branch, which it passes over in silence.
- the-merge-replay.md, last paragraph: the undo "runs the same command the other way" omits the refresh. Minor.

### 6. Fit

`design@cli@a-manifest-above-the-work-tree-is-another-repository-s` already holds this rule for
`history`, with `in_the_work_tree` beside the new function. The new subject and the code neither cite nor reuse it. Someone changing one
will miss the other. They do need different comparisons (finding 1), which is worth saying.

The set-aside message for a stray scratch directory: the commit message says it is left alone "in the same way" as a
slot, but a slot is reported and a stray directory is reported by no verb (trial e). Its cost is disk space
nobody is told about. That is also the state of a real take whose reservation file was lost. Low.

### 7. Outside this change

The undo moves the branch before the files. With an edit made since to a file the undo would write,
the branch goes back, `read-tree` refuses, and the new base's changes remain staged (h2b). It lost
nothing, and the two-line form did the same. An edit between a rewrite and its undo is ordinary, so
the message or an issue could say how to finish: set the edit aside, then run the `read-tree` part again (not tried).

A bare repository in scratch still reaches the outer pool, as `top_level` answers `None` there.
I know of no ordinary reason to run a pool verb in one.

## What held

| Challenge | Result |
| --- | --- |
| `move-commits --onto --apply` with rewritten times: base | Fails after the move, as reported |
| The same, new: from the principal checkout, a subdirectory, a linked worktree on its own branch, and with a clean submodule | Exit 0, clean status |
| Submodule with a new commit | Refused before any move |
| Undo from a subdirectory with rewritten times | Restores branch and files |
| Undo after a newer commit | Refuses, files untouched |
| Slot on a branch: take, list, release, prune | Others work, slot untouched, scratch kept while leased |
| Slot whose `.git` is gone | Not reset or removed, `take` uses another |
| Stray file and directory in scratch | No verb stops, prune leaves both |
| Finding on the index | Reproduced: clean status without locks, refusal, refresh exit 0 with a real edit, rebase. Only on 2.53.0 |
| Issues: `git clean -xdf`, feature removal with ignored and hidden edits, two authors, killed rewrite | Reproduced, apart from the sentence in 5 |

Changed tests: none lost what it protected. The two placement tests now show that the unreserved
checkout and scratch survive a prune, stronger than the refusal they had. The detached-slot test no longer
expects a refusal and still checks the note. `history_replay` runs the whole undo line.

`cargo klarch check` passes.

## Not checked

- Windows and macOS, and Git 2.40 or 2.43. Windows PowerShell 5.1 has no `&&`, so the undo
  line would not parse there. That is from knowledge, not a trial. The README promises POSIX quoting only.
- A project in a subdirectory of its repository: the history run reached the file update only from the
  top without a manifest. My fixture's record was incomplete, so generation refused. In t9, `take`, and `release` from inside the slot, work for such a project.
- The issue on forgetting an unmounted worktree: read against the code, not run.
- Two takes racing with a slot being switched.
- Whether a changelog entry is due. None was added, and the printed text is internal by policy.
