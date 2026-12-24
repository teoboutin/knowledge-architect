# Review of the worktree and history instructions, and of the Git library's interface

Revision 0bd6dbe0f, compared with tag v0.12.0. Checkout: pool slot 3, not edited (only `target/` was built).
Linux, Git 2.53.0. I built both versions and ran them in trial repositories in this scratch directory
(`trial`, `t2`, `t3` for the pool, `h1` to `h4` for history). I had the owner's personal and project instructions
in context, and no conversation about this work. No agent was launched. No process of mine is left running.

## Answers

1. **Upgrade.** Someone who reads the entry first and follows its five steps loses nothing they were told about and
   leaves nothing large behind. The paragraph for someone who **already upgraded** does not work: it fails
   on a held slot, and never mentions the old scratch directories, which the new `list` and `prune` then misreport (F1).
   The entry on what a release gives up describes 0.12 wrongly and omits the change to `prune` (F2).
2. **README.** What it says matched every behaviour I tried. A few conditions of `history` went missing (F5).
3. **Agent instructions.** The slot advice is followable, but does not say what to build or in which slots, and the obvious
   reading can miss the memory problem (F4). The Git version is where a failing user is unlikely to look (F6).
4. **Architecture.** What remains is coherent and grouped by a stated criterion. Four public functions have no caller
   outside the crate (F7). One policy of the pool sits hidden in the library (F8). Commits have two types (F9).

## Findings

### F1. The recovery path "If you have already upgraded" fails and leaves reports and disk behind (demonstrated, should fix)

`crates/cli/CHANGELOG.md` and `CHANGELOG.md`: "`git worktree list` still shows the old slots under
.git/klarch/worktrees/. Remove each with `git worktree remove --force <path>`."

- **A held slot is refused.** In `trial`, slot 2 was still leased:
  `fatal: cannot remove a locked working tree, lock reason: klarch worktree take ... use 'remove -f -f' to override or unlock first`, exit 128.
  A forgotten lease is likely in just this situation. The new version cannot release it: in `t3`,
  `worktree release <old take>` answered `no lease was ended: the slots named are free`, exit 1.
- **`.git/klarch/scratch/` is not mentioned.** It holds the reports, and any build made in scratch. The steps
  for before the upgrade cover it through `prune`. These do not.
- **The new version points at the wrong place.** The two versions share `.git/klarch/takes/`. So the new `worktree list` shows an old
  take at `.knowledge-architect/worktrees/scratch/<old take>`, which does not exist.
  The new `worktree prune --unused-for 0` prints `removed take 20261224-001021`, deletes only the record,
  and leaves `.git/klarch/scratch/20261224-001021` with all its files. A user would believe the reports deleted, or the space freed.
- **It then blocks the good way back.** 0.12 keeps a scratch directory without a record. In `t2`, 0.12's `prune` after
  the new one left both old scratch directories. In `t3`, where the new `prune` had not run, going back to 0.12 for
  `release` and `prune --unused-for 0` cleared everything.

Possible repair, tried in `t3`: tell them to run steps 1 to 4 with 0.12, from a checkout that still pins it, before running the new
`prune`. Otherwise name the scratch directory and the second `--force` for a slot whose holder has gone.
Caution for that repair: 0.12's `prune` also deletes the records of the new version's takes, held ones included
(`t2`: all three records went, then `list` said `no record  holds a lease`). The new version's scratch directories
stay, but a later `prune` keeps those without a record for ever. So it should happen before the new pool is used.

### F2. "0.12 skipped a slot that held such work" is wrong for ignored files, and `prune` is missing (demonstrated)

The entry "releasing a slot now gives up everything" says the next take deletes "edits, commits made in the slot and ignored files, where
0.12 skipped a slot that held such work".

- 0.12 did not skip a slot for an ignored file. It reused the slot and **kept the file** (`t2`: `data.dat` was still
  there for the next agent). A project whose slots kept an `.env`, a virtual environment or `node_modules` between takes loses that.
  From this text it would conclude that such slots were never reused.
- The new `prune` deletes a free slot with an edit or a commit nothing else holds. 0.12 skipped both and exited 1.
  In `t2` the new one printed `removed slot 1`, `removed slot 2`, exit 0. The replaced entry said "Pruning can discard that too".
  Neither the entry nor the README's `prune` section says it now. The command's help does.

### F3. The five steps leave three small gaps (demonstrated)

- **Ignored files.** Step 4 says `prune` "skips a slot that still holds a change". 0.12 deleted slot 5, which held
  an ignored `result.dat`, with no message. Step 2 names only "commits and edits". Add ignored files.
- **Moving a feature worktree.** `git worktree move` failed with `No such file or directory` until
  `.knowledge-architect/worktrees/features/` existed. The step gives neither the destination nor the name
  `<branch with / as +>`, on which `transcript list --branch` depends. The `.gitignore` line it needs is in another entry far below.
- **Whose decision.** The README reserves `prune` for the owner, since it can delete the only copy of a report. An
  agent doing an upgrade meets step 4 as a plain instruction. Say that the owner confirms what to keep.

What worked: `list`, `release`, skip messages that name the reason and a way to keep a commit, `--force` for the two skipped slots,
and a feature worktree with an uncommitted edit, which survived and moved.

### F4. "Build it in each slot in turn" does not say what to build, or where (risk, not reproduced)

`.knowledge-architect/handbook/methods/review.md`, "Launch a reviewer", and its source in the methodology bundle.

- **What.** Cargo keeps separate artefacts for `cargo build`, for tests and for `--release`. A main session would naturally run
  `cargo build`. Reviewers then run tests or `cargo klarch`, which is `--release` in this repository. Their
  first heavy builds still all come at once. Say to run the build the readers will need, such as `cargo test --no-run`.
- **Which slots.** The step's own example takes a slot for a transcript reader, who builds nothing. Following the text costs one cold build per reader,
  one after the other. Limit it to slots whose agent will build.
- **When.** "Heavy" has no measure, and "a slot keeps its build" does not say how to tell a cold slot. `worktree list` prints the size of each `target/`.
- The method does not point to the advice on a memory limit in the setup reference ("Agents share the memory of the session"), which serves the same need.

An agent can otherwise act on it: the printed build directory is the slot's own `target/`, so plain Cargo in the slot fills the right place.
CHANGELOG and README repeat the advice with the same gap.

### F5. What a user of `history` no longer finds in the README (small)

- `reword` refuses a branch with a merge and a detached HEAD, both seen in trials. The README lists the merge only
  under `move-commits` and `squash-scattered`. `reword` is what someone reaches for on a branch with a merge.
- `move-commits --after <merge base>` puts commits first. Only `--help` says so.
- `move-commits` refuses while `GIT_INDEX_FILE` is set. `backups` runs. The README states the rule for `worktree` alone.
- `list-large-paths` exits 1 when it finds nothing. The general table of exit codes implies it at best.

### F6. The Git version is stated where a failing command does not lead (small, simulated)

With a stand-in `git` that reports 2.39.5 and refuses `-Z`, `check --staged` failed with
``git cat-file --batch -Z` failed ... unknown switch `Z'`` followed by Git's usage, and "repair what git's reason names".
Nothing names a version. `worktree take` and `commits` over an empty range worked. The setup reference is offered for
"a project command that fails to start", and this one starts. An agent on Debian 12 has to guess. The design accepts Git's own message
(`design@version-control@git-floor`), so this is a trade-off to confirm. The version in that one error message would settle it.

### F7. Four public functions of the Git library have no caller outside it (demonstrated by search)

`create_ref`, `make_tree`, `indexed_paths` and `version` are used only inside the crate and by its own tests. The lint
`unreachable_pub` cannot tell, since `lib.rs` exports them again. They can become `pub(crate)`. `GitVersion` has to stay, since `ReplayError::GitTooOld` holds it.
By the crate's own design "an operation nobody uses any more can go".

Many others have one caller (`stage_edition`, `noted_objects`, `is_shallow`, `clean_slot` and more). I do not count
that as a defect. The owner rejected counting callers, and each can be stated in Git's terms.

### F8. `clean_slot` hides the pool's choice of `target/` (design concern)

`crates/version-control/git/src/worktree/slot.rs`: `clean_slot(path, prefix)` appends `target/` itself. Neither the signature nor its
documentation names the directory. The pool names `target` separately in `take.rs`, `list.rs` and `target_rule.rs`. If someone changes it in the pool, every take silently deletes the cache
the pool exists to keep. The library says that the pool "decides what may be deleted". Passing the path to spare would put the choice in one place.

### F9. A commit is a `String` in some functions and an `ObjectId` in others (design concern, can wait)

`commit_of`, `rev_list`, `branch_commits` and `rev_parse` return strings and `commit_message` takes one. The rest of history, refs and objects use `ObjectId`.
`branch_commits` takes `ObjectId`s and returns strings. Four production callers convert the result of `commit_of` or a listing again, each with its own
error for a case that cannot happen: `history/src/range.rs:51`, `rewrite.rs:62`, `reword.rs:220` and `check/src/commands/history.rs:715`. `feature.rs:96` converts a
stored commit too. There are also three ways to resolve a revision, and the documentation of `rev_parse` admits that it breaks the library's main promise
(tracked in `issue@git@rev-parse-answers-none-for-every-git-failure`). Returning `ObjectId` from `commit_of` would remove most of this. Worth an opportunity issue.

## What withstood the trials

- `take`: output, JSON, reset, a refused `name=kind`, numbered slots after a take id, the refusal of another take's slot, and
  a missing ignore rule, whose message gives the line to add.
- `feature`: output, `+` in the directory name, a refused existing branch, and `a/b` against `a+b`.
- The README's scratch trial, copied as written.
- `history`: a plan moves nothing, exit 0 or 1, `reword` with uncommitted work, `--fixups`, the two printed commands, `backups --drop`,
  a commit that becomes empty, an ignored file in the way, a merge, an untracked file, and a missing base.
- The library's split between careful and disposable worktree operations, its table of modules and its account of errors. I followed a rewrite through
  `fold`, `Replay` and the caller. Which conflicts to accept stays with the caller.

## Not examined

Windows, a real Git 2.43 or older, dropped signatures and notes, the rewriting of generated files, message
encodings, transcripts of an old feature worktree, and other changelog entries. I read `matches_rebase.rs` by name only and ran no test suite.
I did not reproduce memory exhaustion.

The built copy of 0.12 was deleted to free space. `git archive v0.12.0` and `cargo build --bins` make it again in seconds.
