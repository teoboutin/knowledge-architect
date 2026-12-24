# What the Git library and the history commands do today, and for whom

Commit 6e6121841, debug `klarch`, Git 2.53.0 (Debian), Linux. Git facts also on 2.40.0 and 2.43.0. Windows was not
examined. "Ran" is an experiment here, "read" is code. Uses and incidents come from this machine's transcripts.

Rerun: `mkdir bin exp`, copy a `klarch` to `bin/klarch`, then `bash eN.sh`. `rewriting-facts.sh <new dir>` needs only Git.
I wrote sections 1 to 6 before opening the design subjects, except that code comments quote them, that my search for
"patch-id" showed me one line of the subject on verification, and that two false statements found later are in section 7.

## 0. What matters most

| | Finding | Evidence |
| --- | --- | --- |
| 1 | **A rebase over a renamed file is refused although `git rebase` gets it right.** The patch-id check counts the path. It cannot be told from a real fault: the message names neither path nor cause. It refuses a commit partly present upstream too, and a reorder across a rename inside the branch. | Ran on a clone: one comment edited in `crates/git/src/objects.rs`, moved onto 56e9dc559, the move of the three crates. `git rebase` 0.3 s, exit 0. Ours: "its change is not the one it made, by its patch-id". `e2.sh`, `e5.sh`. |
| 2 | **A fold cannot repair what the generator could not read.** Each step inside a fold is regenerated, although only the last one is kept. `fixup!` of a malformed changelog line is refused, and Git's autosquash does it. The advice in one of these messages, "or squash the branch", fails the same way. | It happened on 18 December 2026, twice in a row, to a gather of three commits whose last one adapted the project so that the first could be read (my reading of their messages; Codex session 01a27ad6, L33350 and L33364). `e4.sh`, `e3.sh` gen-wip-toml. |
| 3 | The patch-id check caught nothing that `git rebase` would not also do. With it off, the trees of three histories equalled those of `git rebase`, one of them a `merge=ours` driver that silently drops a change, and one unit test failed, the check's own. | Trial B, section 8 |
| 4 | I found no use of `move-commits --after`, `list-large-paths` or `--keep-anchor-message` in real work. Rewording, folding fixups and `--onto` carry all of it. | Section 2 |
| 5 | Five public functions of `git` have no caller, or only tests. Three date from review code removed on 19 December. | Section 2 |
| 6 | The README, crates.io page and crate documentation of `git` still promise three operations removed in df2de5cc1. | Section 3 |
| 7 | About 20 facts about Git sit in design arguments with their scripts. They hold on 2.40.0, 2.43.0 and 2.53.0, apart from three version differences, one of them new. | Section 6 |

## 1. The ordinary operations

Every rewrite resolves the range `merge-base(<base>, HEAD)..HEAD`, prints a plan, and moves the branch only with
`--apply`. `--base` is needed unless the manifest has `[project] base`. Exit 0 means it would work, 1 it refuses, 2 it could not run.

| | Reword | Reorder, `--after` | Fold, `--fixups` | Rebase, `--onto` |
| --- | --- | --- | --- | --- |
| Uncommitted work | Admitted, untouched | Refused, untracked files too | Same | Same |
| Range | One line of single-parent commits | No merge | No merge | No merge |
| Also refuses | An unchanged, empty or non-UTF-8 message, or one with a NUL; a commit in another encoding; a commit named twice | An order that changes nothing; a commit outside the range; a conflict; an emptied commit; a changed final tree | A fixup without an earlier target; nothing to fold; a conflict; a changed final tree | A base already in place; a conflict; an emptied commit; a changed patch-id |
| Plan writes | Nothing | Objects no ref reaches | Same | Same |
| Leaves | Backup ref, two reflog entries | The same, and updated files | Same | Same |

After `--apply`, all print the backup, one line that goes back and one that drops the backup. The printed way back worked (`e1.sh`).

**What a caller has to know and is not told**

- `--base <commit>^` gets past a merge lower in the branch (`e6.sh` merge-below). The refusal does not say so. It also
  lists ordinary commits brought by the merge as "its parent is not the commit before it".
- Another branch or tag inside the range stays on the old commits, silently (`e6.sh` other-branch; known).
- Committer name and date are kept. `git rebase` sets new ones. A rewrite never signs again, even where Git is configured to.
- A stacked branch after a squash merge needs `--onto main --base <old parent branch>`. With `--base main` it is refused as emptying commits, and Git would drop them (`e2.sh` stacked, wholly-upstream).
- `--onto` on a branch with no commit of its own is a fast-forward, reported as "0 commit(s) written; each commit's change carried" (`e2.sh` behind).
- The plan of `--onto` lists no commit, only their number. The other plans list them.
- A file ignored only by the user's own global ignore file counts as untracked, so a `.swp` file stops a rewrite where
  `git status` says clean (`e5.sh`). The message explains it. An unrelated untracked file does not stop `git rebase` (fact A4).

**Generated files** (`e3.sh`). Each new commit is written again through the checker.

- Entries added to two crates' changelogs conflict in the assembled file. `git rebase` stops, ours resolves it. The
  transcripts show this in real work, for the generated issue indexes. This is the feature that pays for itself.
- A conflict in a changelog itself is refused, with a long message. The cause comes last: the conflict markers are read as malformed entries.
- If the generated file at HEAD was stale, any reorder or fold ends in "the tree at HEAD changed", naming no path.
- A commit in the range whose record cannot be read, such as a broken manifest, blocks the whole rebase even when the next commit repairs it. A dangling citation does not.
- It costs about 0.55 s per commit here: 11 s for 20 commits, again for `--apply`, with no output meanwhile. Without a project, 200 commits take 1.5 s, and `git rebase` 0.2 s.

## 2. Guards, options and public functions

**Uses found** (`usage.py`, all projects on this machine, 6 to 23 December). Counts are of commands typed by agents, and
approximate. Trials of the commands themselves are mostly left out. Other machines are not covered.

| Command | `--apply` | Sessions |
| --- | ---: | ---: |
| `reword --message-for` | 167 | 48 |
| `reword <commit> --message-file` | 12 | 5 |
| `squash-scattered --fixups` | 30 | 13 |
| `move-commits --onto` | 19 | 13 |
| `squash-scattered` naming commits | 1, and 3 more planned, two of them refused (finding 2) | 2 |
| `move-commits --after`, `list-large-paths`, `--keep-anchor-message` | 0 | 0 |

Sessions of two rows can overlap. The goal register asks for tools that "examine and reshape" history, so no use in
three weeks is a reason to ask the owner, not to remove.

### Guards

| Guard | Who meets it | If it were gone | Judgement |
| --- | --- | --- | --- |
| Conflict, emptied commit, final tree unchanged | Conflicts refused in at least four working sessions (15b9dba3, 4428a073, a3408280, ac1dddd8); `crossed` in `matches_rebase.rs` shows a clean merge with another final tree | Wrong or lost content | Keep |
| Patch-id | Finding 1. No real use met it yet, since the crates moved only on 23 December | Nothing lost that I could find. It does stop a `merge=ours` driver from dropping a change, which Git does silently | Costs more than it protects. At least name the path |
| Merge in the range | A branch that merged main | A merge flattened | Keep |
| The same through a replace ref or a grafts file | Nobody known. Needs `git replace` or a file Git calls deprecated | A merge flattened in that clone | Free in code (`--no-replace-objects`), but it has five tests and a subject |
| Single parent that is not the previous commit | Only beside a merge, or with a grafts file | Nothing: the merge is refused | Unreachable alone |
| HEAD detached | A slot, a stopped rebase | A detached commit | Keep |
| HEAD on a tag or remote ref | Only after `git symbolic-ref HEAD refs/tags/x` by hand. `git checkout <tag>` detaches | It would move the tag | Unreachable in practice, cheap in code |
| Malformed author line in a reword plan (`reword_object_refusal`) | Imported history only. `git commit` cannot make one | The plan says yes, then `--apply` stops with "no ref moved" | One process per commit, a dry replay and a second hash with `--literally`, for a better exit code. Drop candidate |
| NUL in a message | A binary file given by mistake | Git 2.40 and later refuses it itself. Below that Git would write it | Only the 2.38 floor of `reword` keeps it useful. A few lines |
| Message not UTF-8 | Only tests and trials found, but an editor saving Latin-1 is ordinary | A commit nobody can read | Keep, one line |
| Commit with another `encoding` header, and text crossing two encodings in a fold | Only tests and reviewers' trials found | Garbled text in a project that mixes encodings | `encoding.rs` is 150 lines plus three tests and 60 lines of design. Refusing any fold or reword that touches such a commit would do |
| Unchanged message | Agents who run a reword twice, also seen | A backup for nothing | Keep, cheap |
| Verification of a reword | Only a faulty Git or our own bug. Its test needs a fake Git that alters objects | Nothing | A self-check. The headers it compares were just copied |
| `GIT_INDEX_FILE` refused at the entry of `history` | A shell that exported it. In transcripts, only tests | With the entry check off, `move-commits` still refused before writing, through `worktree_clean`. `reword` and `backups` read no index and worked (trial C) | Redundant for tree changes, needless for the others |
| Git older than 2.40 | Debian 12 ships 2.39 (from memory, not checked) | Git's usage error instead of a clear sentence | Keep one check |
| Resolving a base once | A ref moving between two calls | A plan naming two states | No known case. Harmless simplification either way |

**Variables pinned for every call.** `GIT_DIR` and the like are removed. This has a real case: a pre-commit hook in a linked worktree gets
`GIT_DIR` (H4). `GIT_INDEX_FILE` is kept for `check --staged`, also real: with `commit -a` it names a lock file (H2, H3).
The user's ignore file is pinned away for the checker's walk. The history commands inherit that and gain nothing from it. The four
pathspec variables are removed for the slot clean only, and any one of them stops `check` (known issue, reproduced).

`merge.renames`, and merge drivers from `.gitattributes`, are not pinned. With `merge.renames=false`, 2.53.0 reports a conflict that
2.40.0 and 2.43.0 do not (R3 in the facts script).

### Public functions of `git` nobody calls

| Function | Callers |
| --- | --- |
| `binary_patch`, `merge_bases`, `tracked_files` (all of `review.rs`) | None, not even a test. Written on 17 December for dispatched reviews, whose code left on 19 December (5f883f650) |
| `paths_changed_since` | Its test. Served an option of the old record search |
| `main_worktree_path` | Tests. `transcript` now uses `registered_worktrees`, while a comment in its Cargo.toml and a test recipe in `transcript_redact.rs` still name the old one |
| `merge_tree`, and its own version check | Tests only. The replay calls the private version |
| `stage_generated` | Tests only. Production calls `stage_edition` |

`create_ref`, `make_tree`, `indexed_paths`, `replay`, `MERGE_TREE_FLOOR` and `Merged` helpers are used only inside the crate or by tests.

**Who calls the library:** `check` (snapshots, ranges, staging), `model` (walk, ignore rules), `history` (objects, refs, replay),
`worktree-pool` (worktrees, slots, branch refs), `create` (ignore rules, init), `cli` (top level, trees for the hook), `gates` (clean tree),
`query` (dates), `transcript` (worktrees). `mutate` keeps a wrapper of its own.

## 3. Documentation that disagrees with behaviour

| Where | Says | Is |
| --- | --- | --- |
| git README "The worktrees" and "More history"; crate documentation in `lib.rs`; CRATES-IO.md "detach, clean" | Finds a commit HEAD reaches that no ref does; cleans untracked files "no ignore rule covers"; lists commits only one tip reaches | Removed in df2de5cc1. `clean_slot` deletes ignored files as well |
| git README "Refs" | Lists refs "with each one's object type and the target of a symbolic ref" | `ListedRef` has a name and an id |
| Module comments of `history.rs` | "the commits only one tip reaches" | Same removal |
| git README "The worktrees" | "removed without `--force`" | True of `remove_worktree`. `remove_slot`, which it does not mention, passes one |
| `move-commits` result | "applied: 4 commit(s) written" after "rewrite 2" | Two were kept with their ids. It counts the range (`e1.sh` reorder) |
| `move-commits` plan | "note: X carries a note ... which stays on the old commit" | Printed for commits the move keeps, whose note stays right (`e8.sh`). `reword` gets it right |
| Folds and gathers | "messages and authors kept" | A gather replaces messages, and one author is dropped (known issue; `e6.sh`) |
| `reword --help` | A paragraph on how clap holds the values | A code comment that reached the user |
| `parse_merge_tree` comment | Git names a path "once per stage" | Not with `--name-only`, on all three versions (R6 in the facts script). The code that removes repeats has no work |
| Refusal with conflict and unreadable generated file | Ends with "commit X is X as the rewrite would write it" | Printed even when both ids are the same |
| Two git subjects, one git issue, several comments in `check` and `model` | `index --staged` | The command is `generate --staged`. `klarch index` does not exist |
| Test recipe in `history_replay.rs` | Remove the line of `report_move` that prints `backup::undo_worktree` | No such line. The way back is one command now |

The CLI README's account of the five commands matched what I ran. It does not mention finding 1, finding 2 or the `--base` way around a merge.

## 4. Tests

### They protect something

| Test | Why |
| --- | --- |
| `matches_rebase.rs`, `autosquash.rs` | An independent answer, Git's own. They have no rename and no `--onto`, which is why finding 1 is invisible |
| `history_replay.rs`: `a_reorder_regenerates_...`, `a_conflict_at_a_file_the_commit_does_not_generate_...` | The feature Git lacks |
| `replay.rs`: conflict, dirty tree, ignored file, emptied commit, same-bytes file | Real refusals or a repaired defect |
| `a_plan_run_writes_nothing_...`, `apply_replaces_the_named_messages_...`, `apply_with_a_dirty_tree_...` | The most used command |
| `a_batch_larger_than_a_pipe_buffer_does_not_deadlock` | A hang that happened |
| `the_index_snapshot_is_the_tree_a_commit_would_record` and the staging tests | `check --staged` and `generate --staged` in a hook |
| `a_branch_name_opening_with_a_dash_moves_no_ref...` | Git really renames the current branch to a commit id (W1 in the facts) |

### They pin a detail, an unreachable case or a duplicate

Judged by reading, except where a trial is named.

| Test | Why |
| --- | --- |
| `history/tests/index_file.rs`, `testing/tests/history_index_file.rs`, `history.rs::history_refuses_while_git_index_file_is_set` | Three tests, two of them whole programs, about 250 lines, that no Git runs before one refusal. "Before any Git" matters to nobody, and trial C shows a second refusal behind it. One at most |
| `the_output_of_merge_tree_...`, its repeated paths | Output Git does not produce |
| `git_too_old.rs`, its half on `merge_tree` | A function nobody calls. The other half is useful |
| `a_failed_verification_moves_no_ref_and_exits_1` | A fake Git that alters objects while writing them |
| `the_verification_reports_each_change_a_reword_must_not_make`, and the header cases of `the_verification_names_each_departure_...` | Compare copied headers. The patch-id case pins finding 1 |
| `a_new_commit_git_refuses_to_write_is_refused_by_the_plan`, `git_s_object_check_is_made_over_...` | Need `--literally` to build the case |
| `a_head_on_a_tag_or_a_remote_tracking_ref_is_refused` | Hand-made HEAD |
| `a_parent_that_is_not_the_commit_before_it_is_refused`; the graft and replace halves of `a_merge_in_the_range_...`, `a_reword_writes_nothing_over_a_merge_...`, `a_replace_ref_hides_no_parent_...`, `the_blobs_a_range_adds_are_the_stored_objects_...` | Five tests for grafts and replace refs. One would do |
| `a_piece_passes_...`, `a_fixup_gives_its_target_no_text_...`, `a_gather_writes_no_message_...`, `no_fold_writes_text_...` | Four for mixed encodings. The last covers the behaviour |
| `a_gather_takes_its_anchor_and_its_message_as_asked` against `the_commits_named_gather_at_the_anchor_...` and `a_gather_takes_the_anchor_named_...` | The same claim twice, by unit and through `run` |
| `the_fixups_follow_..._row_by_row` against `autosquash.rs` | Same rows. The second compares with Git and is the stronger |
| `a_git_path_keeps_a_carriage_return_ending_its_name` | A slot file name ending in a carriage return. The only names passed are ours |
| `the_paths_changed_since_a_commit_...`, `the_main_working_tree_has_no_main_worktree_path` | Test functions nobody calls |

Most comments list exact source edits, and two are stale: `transcript_redact.rs` names a removed `main_worktree_path` call, `history_replay.rs` a removed line.

**Missing:** a rename with `--onto` or a reorder; a fold that repairs an unreadable commit; what the plan prints. Trial A passed every
test of `git` and `history`, and the three history files of `testing` I ran.

## 5. Open issues

| Issue | State |
| --- | --- |
| `history` a-hidden-edit-... | Accurate, both flags (`e7.sh`) |
| a-rewrite-killed-..., the-printed-undo-... | Not rerun. The code still has the gap |
| gathering-commits-of-two-authors-... | Accurate |
| list-large-paths-lacks-lfs-... | Accurate. No use of the command seen, so low value |
| reword-names-no-citation-... | Accurate |
| the-dropped-options-of-reword-... | Accurate but mixes three questions. Only `--replace` and `--filter` have a word from the owner. The silent stacked branch deserves its own entry |
| three-cases-of-the-merge-replay-... | Accurate for the plan lines and the swap. The first is a stop, reached by a gather already |
| `git` the-ignore-match-follows-the-case-... | Accurate (`e7.sh`) |
| the-worktree-prefix-is-decoded | Title wrong. It is an error now, no longer a wrong prefix. Every tree-changing rewrite of a project in such a directory exits 2 |
| paths-are-decoded-outside-the-listings | Accurate for `last_changed`, rerun. Drop `main_worktree_path`, which has no caller |
| a-pathspec-variable-... | Accurate, all four stop `check`. Its table names `stage_generated` and `index --staged` |
| history-rs-is-past-one-read | Probably obsolete. The file went from 76,954 to 57,299 bytes, about 22,000 tokens at the old ratio. `rewrite.rs`, at 64,796 bytes, is now near the limit |
| rev-parse-answers-none-... | Accurate. No failure ever seen |
| the-report-of-dropped-signatures-names-no-rival | Obsolete. It asks for a rival because old rules wanted one |
| whom-the-git-library-serves-... | Mostly the same. The one real question, whether other tools may use the library, is in tools-run-git-past-the-wrapper |
| tools-run-git-past-the-wrapper | Accurate in kind, stale in number: 29 files start Git, not 15, all but two of them tests |
| a-shallow-clone-shortens-the-range-... | Accurate: 1 commit judged of 2, passed (`e7.sh`). This project's own option prevents it |
| a-commit-s-tree-and-a-range-... (replace refs) | True, and no case known |
| the-head-on-paths-... | About wording of a subject. Goes away with the rewrite |
| arguments-reach-git-unchecked | Accurate: `klarch commits -- --stdin` prints "no commit is in range", PASSED, exit 0. The one symptom that could fool a gate |
| the-git-library-s-failure-contracts-on-one-branch | Only groups three others. Drop candidate |

Not recorded anywhere I found: finding 2, the false note, the wrong count, "the tree at HEAD changed" with no path, and the time per commit.
Finding 1 is mentioned in one sentence of a design subject, as a consequence.

## 6. Facts about Git worth keeping on their own

`rewriting-facts.sh` runs them again. Outputs for the three versions are beside it.

| Facts | Now inside |
| --- | --- |
| What a pre-commit hook receives in four kinds of commit (H1 to H4); a relative `GIT_INDEX_FILE` counts from the top (I1) | `index-file-variable-kept`, `repository-variables-dropped` |
| Exit codes of `rev-parse --show-toplevel` and `--is-inside-work-tree` (T1) | `failed-git-is-an-error` |
| `%B` adds a line feed and converts; `commit-tree` converts Latin-1 with a warning; `hash-object` stores bytes silently (M1 to M4) | `commits-rewritten-from-the-raw-object`, `reword-refuses-a-message-that-is-not-utf-8` |
| `hash-object` refuses a NUL and an author without email, and writes nothing without `-w` (O1) | `report-before-apply`, `a-message-holding-a-nul-...` |
| What grafts and replace refs hide from which command (G1, G2) | `stored-objects-read-...` |
| `log.diffMerges`, `diff.relative`, the echo of `--end-of-options`; `rev-list --objects` names a copied blob once (L1 to L3, P1) | `git-output-read-in-a-form-...`, comment of `added_blobs` |
| A symbolic ref to nothing is listed by no `for-each-ref` (P2) | comment in `refs.rs` |
| Shallow clone: no merge base, or a complete linear range (S1). A fresh clone has no reflog for `origin/main` (S2) | two subjects of `every-command` |
| `merge-tree` follows renames; a file added to a renamed directory conflicts; merge drivers run (R1, R5, R7) | nowhere |
| `patch-id` counts paths, and context unless `-U0` (R2, R4) | `a-replay-is-verified-...` |
| Autosquash without `-i` folds nothing on 2.40.0 and 2.43.0. The existing finding says "inferred, not measured" (A2) | `grounding@version-control@automatic-squash` |
| `--empty=stop` is refused by 2.40.0 and 2.43.0 (A1) | comment in `matches_rebase.rs` |
| Rebase drops a commit already upstream and tolerates unrelated untracked files (A3, A4) | nowhere |
| Each pathspec variable breaks `check-ignore --stdin` (V1); `core.ignorecase` changes its answer (V2) | two issues |
| `ls-files -s` lists an `add -N` entry, `diff --cached` does not (N1) | comment of `snapshot_entries` |
| `worktree add -b -M` renames the current branch (W1) | comment of `add_branch_worktree` |

Three version differences: A1, A2, and `merge.renames`, which `merge-tree` honours on 2.53.0 but not on 2.40.0 or 2.43.0.
I did not rerun the gpg output of `log.showSignature`, the date-order case of `rev-list`, the backslash rule of Git for Windows,
or the autosquash table, which has its own test. Autosquash and signature output also deserve a finding.

## 7. The current design subjects

### False today

| Subject | Statement | Fact |
| --- | --- | --- |
| `git@replay-and-fold-...`, `history@a-tree-changing-rewrite-replays-...` | The replay gives a scripted rebase's trees or stops where it stops, with one exception | The merges do. The commands refuse three more kinds: a rename, a change partly upstream, a fold with an unreadable step. The test covers none of them |
| `history@fold-and-rebase-are-modes` | `--fixups` departs from Git in two ways | Finding 2 is a third |
| `history@generated-files-regenerated-...` | The hook writes "each new commit" again | Also the intermediate steps, which are no new commit |
| `history@every-command-refuses-the-index-file-variable-...`, and `git@index-file-variable-kept` | A rewrite under the variable would update another index | `worktree_clean` and `update_worktree` each refuse it (trial C) |
| `git@index-file-variable-kept` | One caller of the worktree operations, which runs each in a slot | Feature worktrees, `transcript` and `cli` call them too |
| `git@failed-git-is-an-error` | `main_worktree_path` serves `transcript`; only three calls degrade | No caller. `rev_parse` also degrades, as its issue says |
| `git@operations-in-modules-by-domain` | Lists the modules; a module is read whole | Leaves out `review.rs`. `rewrite.rs` is near the limit |
| `git@merge-replay-needs-git-2-40` | A second caller of `merge_tree` meets the refusal | There is no first one |
| `history@history-output-shape` | Prints the checks that passed | It prints the result, and failures only |
| `git@index-file-variable-kept`, `git@paths-to-git-with-slashes` | `index --staged` | `generate --staged` |
| `grounding@version-control@automatic-squash` | Not measured | Measured (A2) |

### True, but no longer worth a subject of its own

- **Argued against a rival nobody would propose:** `git-is-asked-through-invocation` (an operation that starts Git itself), `history-prints-text-alone`, `a-revision-is-resolved-once`, `operations-in-modules-by-domain`, `the-library-brings-no-parse-...`, `history-depends-on-git-alone`.
- **`a-rewrite-names-each-commit-whose-signature-it-dropped`** says itself that it has no argument. A sentence beside the drop is enough.
- **Mixed encodings** take three subjects. The reader's question is one: what happens to a message that is not UTF-8?
- **Replace refs and grafts** take two subjects and 25 lines of script for a case nobody has met.
- **Comparisons with triocfd** explain where a choice came from. `--allow-other-refs`, the positional check and its abort on every exit no longer help someone changing this code. `grounding@git@rebase-interruption` serves only one of them.
- **"The session ranked", "which no goal ranks"** in `reword-takes-each-message-from-a-file`, `a-gather-sits-at-its-anchor` and `index-file-variable-kept` admit that nobody weighed the choice.
- **`fold-and-rebase-are-modes`** says the owner expects the rebase mode to be rarely useful. It was applied 19 times in three weeks. That is worth telling the owner.

### Questions a contributor brings that no subject answers from its title

1. Why not simply run `git rebase`? The answer is in three places. What use supports: generated files, a plan first, no stopped rebase, a way back.
2. When will a rewrite refuse something Git accepts, and what do I do then?
3. Why does the reword plan write nothing while the others write objects? The special path for malformed authors exists only for this.

## 8. Trials in the slot, reverted

The sources are restored. Rebuild before using `target/debug/klarch` in the slot: it may come from a trial.

- **A**, `trial-A-hook-on-closing-steps.diff`: runs the hook inside a fold only at a conflict or at the last step. The changelog case of
  finding 2 then succeeds and the tests I ran pass. An unreadable step that also conflicts is still refused. I did not replay the December case.
- **B**, `trial-B-no-patch-id.diff`: no patch-id comparison. See finding 3. Three histories compared with `git rebase`: rename, partly upstream, `merge=ours`.
- **C**: the entry check on `GIT_INDEX_FILE` disabled.

## 9. Not covered

Windows, SHA-256 repositories, real signatures, submodule changes inside a rewrite beyond a dirty one, network filesystems, and the two
planned commands. I read `snapshot.rs`, `listing.rs` and the staging code but tried them only through `check`. Section 4 rests on
reading, so mutate or remove a test before trusting a line of it. Transcripts older than the harness keeps are missing.
