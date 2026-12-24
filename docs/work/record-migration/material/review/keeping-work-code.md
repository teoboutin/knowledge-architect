# Correctness review: backups by age or by name (18f07a4f1, read at 414a64ba2)

I read the owner's messages copied into my context (platforms job, migration
branch); they did not bear on this review. git 2.53.0 only, on Linux.

Questions: 1 do help, README and changelog hold over the whole cycle; 2 can an
ordinary use lose something without timely notice; 3 did a removed test protect
something; 4 did the other removals change behaviour or leave dead code or false text.

## Verdict

The code does what was intended. One defect is worth fixing before merge: the printed
clean-up command names a program that does not run here. The rest is two test gaps
and stale text.

## Findings

### 1. The printed clean-up command cannot run in this repository (demonstrated, medium)
crates/version-control/history/src/rewrite.rs:133 prints a literal
`klarch history backups --drop <ref> --apply`. This project, and every Rust project
`init` sets up, runs `cargo klarch`. Pasted as printed (trial2.log):
- With this machine's PATH: ~/.cargo/bin/klarch is 0.10.0, "unrecognized subcommand 'history'", exit 2.
- With no installed klarch: "klarch: not found", exit 127.
- With the build from this checkout named klarch: works.

`design@check@declared-command` ("Print a command this project can actually run") covers
this case. The guide and Contribute tell agents to run the printed command. The undo is
plain git, so it is unaffected. The failure drops nothing, but the routine meant to stop backups
piling up fails at its first step.
Cause: `history::run` receives `manifest.base()` and not `manifest.command()`
(crates/cli/src/cli/mod.rs:588). Without a manifest, `klarch` is the declared default.
The test strips the prefix "...: klarch " and runs the test binary, so it cannot notice.

### 2. Two properties lost their only test (demonstrated by mutation, low)
Run against git, history, worktree-pool and testing crates (mut.log):
- The commit id in the listing. The old test asserted `  <ref> <id> `. Printing no id
  now survives. That id is the one thing in the output that lets someone restore a
  backup dropped by mistake (`git update-ref <ref> <id>`).
- Quoting the ref in the clean-up command. Replacing `quoted(&backup)` by `backup` survives.
  The undo line has an end-to-end test with a hostile branch name; this new line does not.
  The code is right today: I pasted it for a branch holding `'`, `;`, `$(`, `&` and `é`.
The displayed number of days is unchecked too (minor).

### 3. "Each rewrite prints the command that drops its own backup" is too wide (demonstrated, low)
crates/cli/README.md. Two outcomes leave a backup and print no such command, both exit 1:
the branch was not moved, and the files could not be updated (trial3.log, last trial below).
In the second, withholding it is reasonable. The text should say "a rewrite that succeeds".

### 4. Text left false (read, low)
- crates/version-control/history/Cargo.toml, description: backup refs "dropped only where another
  ref holds their commits". This is package metadata, so it is published.
- crates/testing/tests/history_reword.rs:4 cites
  `design@history@backups-drop-only-what-another-ref-holds`, which no longer exists. The
  checker does not read this file, so it reports nothing.
- crates/version-control/git/src/refs.rs:21: the reason "would read as no other holder of a commit".
  Same reason in history/docs/design/general/every-command.md:54.
- crates/version-control/git/src/worktree.rs:1-3: module text still lists "detached at a commit" and
  "cleaned of its untracked files". The functions are gone.
- git/docs/design/general/what-the-library-offers.md:59 and :68, and the open issue
  a-pathspec-variable-of-the-caller-reaches-every-invocation-but-the-clean.md:8 and :25, describe
  `clean_untracked` as present.
- refs.rs, test comment "Git before 2.53.0 replaces the link and later ones refuse": the grounding
  says 2.40.0 and 2.43.0 replace, 2.53.0 refuses, and versions between were not tried.

## Question 2: what can be lost
No silent loss found. What a person should know:
- A drop by age can have no grace period. With objects over two weeks old and no reflog
  entry, one plain `git gc` straight after the drop removed the commit (trial3.log). README
  and help say Git may collect; they do not say it can be at once.
- Name and id are printed before anything is dropped, also with `--apply`. Nothing marks
  a backup whose branch is gone. The changelog asks the reader to look for this.
- Refs are shared by every worktree of a clone, so `--older-than 0d --apply` also drops
  other sessions' fresh backups. They are listed. This follows from the agreed design.

## What held (all demonstrated)
- reword, undo, move-commits, clean-up, on three branches including `feat/two` and the
  hostile name. Clean-up drops its own backup alone. `-2` suffix handled. Undo still works
  after the clean-up while the objects exist.
- Repeating a clean-up, a short name, and the bare prefix: refused, exit 2, nothing dropped.
- By age: strictly older, to the second. A name without a time, or in the future, never selected.
- Symbolic ref under the prefix: listed like the others, the link alone deleted, the branch
  kept. A dangling one is not listed and cannot be dropped, as before.
- A ref to a blob is dropped by age like any other. A ref to a missing object does not stop the listing.
- Linked worktree and packed refs: fine.
- `gc.auto=0`: with `gc.auto=1` and 800 loose objects, reword and move-commits --apply started no
  gc in 84 traced lines. The project's own script agrees for each command.
- No code caller of the removed functions or `ListedRef` fields remains. Clippy with -D warnings and
  fmt are clean. The tests of the four crates pass. The only rustdoc warnings are the known
  `Invocation` links.

## Question 3: the removed tests
| Removed | Assessment |
| --- | --- |
| Holder search, prunable worktree, symbolic holder, bare HEAD | Protected the abandoned rule only |
| Symbolic ref or non-commit under the prefix | The part that matters, the target survives, is in the refs test. Removing `--no-deref` from create, move or delete is caught each time |
| gc argument tests | The option had no effect. They also pinned `--no-deref`, now covered by behaviour |
| `clean_untracked`, `detach_at`, `unreached_commit_since` | Only tests called them. `clean_slot` under literal pathspecs is still covered, and so is the excludes pin, in another test |
| worktree-pool "commit a ref reaches is taken" | Its named mutation was in a function the pool no longer called |

I ran 19 mutations: 14 were caught, 5 survived (mut.log). Survivors
besides finding 2 (days, id, quoting): `clean_slot` without its `GIT_INDEX_FILE` refusal, and `reset_detached_slot`
without resolving its commit. slot.rs is not changed by this contribution, so neither is a
regression. I did not check whether earlier refusals in the pool make them harmless.

## Not covered
Other git versions, Windows and macOS, the full gates, and the record's prose beyond the
statements above.

Last trial (move refused by a hook, exit 1): printed "not moved", the reason and the backup, no clean-up.
Scripts: trial.sh, trial2.sh, trial3.sh, mut.py. One part of trial3 ("move refused") was spoiled by a
lock my hook left; I repeated it in repo4.
