# Open defects of the tools, before 0.13.0

Question: which open `defect` issues at git, worktree-pool, history, mutate, transcript and cli (20) should be
repaired before 0.13.0, which are quick, which can close and which can wait.

Read and tried at commit 2cd37811d, with the release build of the slot and Git on Linux, in repositories made
under `t/` beside this file (`env.sh` sets the variables). "Tried" means that I saw the behaviour here. "Read"
means that I read the code. Nothing was tried on macOS or Windows.

| Issue | Still there? | Who would meet it | Group | Repair and cost |
| --- | --- | --- | --- | --- |
| git@a-shallow-clone-shortens-the-range-commits-judges | Yes, tried. Of 3 commits, a clone of depth 1 judges 1 and prints `PASSED`, exit 0. `[commits] refuse-branch-shas`, which guards against it, is absent from the manifest `init` writes. | A project whose own CI clones shallowly and fetches the base. The workflow that `init` writes uses `fetch-depth: 0`, so it is safe. | Before | In `commits`, check/src/commands/history.rs:272: where `git::is_shallow` and `git rev-list --max-parents=0 <range>` lists a commit, refuse with exit 2 and name `git fetch --unshallow`. Tried at depths 1, 2, 3 and 9: a commit appears for the first three and none at 9. At depth 3 all 3 commits were there and it would still refuse, since the merge base is missing. About 15 lines and one test. |
| worktree-pool@git-in-scratch-reaches-the-principal-checkout | Yes, tried. `git add -A` in scratch staged an unfinished README.md of the principal checkout. New in 0.13: scratch was below `.git` in 0.12, where Git refuses with "must be run in a work tree" (tried). | Any agent that works in scratch. It happened to two reviewers. `reset --hard` or `checkout .` typed there would discard the owner's edits (inferred). | Before | In `take_slots`, worktree-pool/src/take.rs:248, call the existing `git::init_repository(&scratch)` after `create_dir`. A few lines, two tests and the design subject. See "One repair for two issues". |
| worktree-pool@git-clean-in-the-principal-checkout-deletes-reports | Yes, tried. New in 0.13 for the same reason. The handbook does not mention it. | Someone who runs `git clean -xdf` to get a fresh build while agents work or reports wait. No loss reported. | Before | The same line repairs it. Otherwise one sentence in the handbook. |
| git@a-pathspec-variable-of-the-caller-reaches-every-invocation-but-the-clean | Yes, tried with all four variables. Also met with no variable in a profile: `git --literal-pathspecs commit` exports the variable to the hook, and `check --staged` then exits 2. | Users of a Git front end that passes `--literal-pathspecs`, with our check as a pre-commit hook. From memory, Magit does by default; not checked. They cannot commit from it. The message is loud and misleading. | Quick | Remove `PATHSPEC_VARIABLES` (git/src/worktree.rs:214) in `Invocation::run` (git/src/invocation.rs) beside `REPOSITORY_VARIABLES`, and drop the loop in `clean_slot`. About 10 lines, one test, one sentence in two design subjects. |
| git@arguments-reach-git-unchecked | Yes, tried: `-- --stdin` and `^HEAD` pass, exit 0. `..HEAD` passes too, which a script gives when its base variable is empty. The output says `no commit is in range`. | A CI script with an empty variable, for `..HEAD`. Nobody for the others. | Quick | git/src/history.rs:84: pass `--end-of-options` before the range (tried: `--stdin` is then refused). In `commits`, refuse a range that starts with `..` or `^`. In `ignores`, git/src/listing.rs:18, put `--` before the path (tried). About 10 lines and a test. Whether an empty range should pass is another question; `main..HEAD` on main is ordinary. |
| git@paths-are-decoded-outside-the-listings | Partly worse than recorded, tried: the issue of a component in `données/io` is listed as `uncommitted` although it is committed. | `last_changed`: anyone with an accent in a directory name. The rest: a file name that is not UTF-8, so nobody. | Quick for `last_changed`, the rest later | git/src/history.rs:28 and `parse_log`: add `-z`, split on NUL and strip the newline before the first path of a commit. About 10 lines and a test. Keep the issue for the rest. |
| cli@init-and-new-component-read-a-path-by-the-machine-s-disk | First half yes, tried. Second half read only. | An absolute path through a link, such as /tmp on macOS. The message names a wrong cause and a relative path works. | Quick for the link, the README case later | `project_relative`, cli/src/create/command.rs:1270: where `strip_prefix` fails, resolve the nearest existing parent of both and try again. About 10 lines and a Unix test. |
| git@the-ignore-match-follows-the-case-of-the-disk | Yes, read. `gitignore_files_cover` in the same file already sets the option. | A macOS user who misspells the case of an ignored path. CI on Linux reports it. | Quick | `ignored`, git/src/listing.rs:331: add `-c core.ignorecase=false`. One line, and a test like the one at listing.rs:482. |
| mutate@a-mutation-of-a-manifest-leaves-the-lock-file-rewritten | Yes, tried: `Cargo.toml restored`, exit 0, and Cargo.lock stays changed. The README of mutate says so. | Anyone who mutates a dependency. Met three times. `git status` shows it. | Quick for a note, the rest later | mutate/src/run.rs: read Cargo.lock at the project's root before the run, and after `restored` (line 521) name it if it differs. Restore nothing. About 15 lines and a test. The refusal and flag that the owner mentioned stay "in the long term". |
| worktree-pool@removing-a-feature-worktree-deletes-ignored-files | Behaviour yes, tried with a `.env`. The advice the issue asks for is in the shared handbook (bundle/integration.md, "including ignored files") since ca3616121 of 21 December, before the issue was opened. Our own .knowledge-architect/handbook-src/integration.md:86 lacks the words. | Someone with a `.env` in a feature worktree. No loss reported. | Quick, then close | Add "including ignored files" and `git status --ignored` at that line and regenerate. Then close, or keep it for the verb alone. The citations in keeping-work.md and feature-worktrees.md need another target. |
| history@a-hidden-edit-passes-the-clean-tree-check | Yes, tried: the plan says `--apply would succeed`, and `--apply` exits 1 after the branch moved. The edit is kept and the undo printed. | Someone who hides a local edit from Git and rewrites a commit of that file. | Later | Belongs with docs/work/history-commands. `run` in history/src/replay.rs already compares `changed` with untracked entries and could compare it with `hidden_files`. The issue's proposal to refuse every path of `hidden_index_entries` would refuse every sparse checkout. |
| history@the-printed-undo-overwrites-an-ignored-file | Yes, read: history/src/backup.rs:112 still prints a bare `read-tree -u -m`. | Someone who creates an ignored file at a deleted path between the rewrite and the undo. | Later | Same plan. Needs a command of our own for the undo. |
| git@rev-parse-answers-none-for-every-git-failure | Yes, read. | Nobody: Git has to fail between two calls. | Later | Changes the signature of `rev_parse` and `Snapshot::object_id`. Both were published in 0.12 as they are, so waiting makes it no harder. |
| git@the-worktree-prefix-is-decoded | Yes, read. | A directory name that is not UTF-8. Nobody. It fails loudly. | Later | Changes a return type and five callers. |
| worktree-pool@a-submodule-in-a-slot-is-not-reset | Not tried; the reset and clean code has nothing for submodules. | No known project uses submodules with the pool. | Later | Small, once someone needs it. |
| worktree-pool@two-branch-names-share-one-feature-worktree-directory-once-the-first-is-removed | Yes, tried. | Someone who names two branches `a/b` and `a+b`. Nobody. | Later | The spelling is the one of 0.12. |
| transcript@the-branch-filter-lists-and-misses-sessions | Yes, read. An empty answer now says that the filter can miss a session. | No case since each session has a worktree. | Later | The issue's leads do not repair the first case. |
| mutate@a-run-s-liveness-is-read-wrongly-outside-linux | Yes, read. | `restore` during a run of another user on macOS. No case in use. | Later | A lock in the record, which changes the public `Record`. |
| mutate@the-hand-mutation-fails-in-several-ways-on-windows | Not tried. | Development on Windows. | Later | Out of scope. |
| transcript@the-transcripts-of-a-windows-machine-can-be-missed | Not tried. | Development on Windows. | Later | Out of scope. |

No issue is wholly solved.

## One repair for two issues

I ran `git init` by hand in the scratch directory of one agent and left that of the other agent of the same take as it was.

| | With a repository | Without |
| --- | --- | --- |
| `git add -A` in scratch | Stays in scratch | Staged README.md of the principal checkout |
| `git clean -xdf` in the principal checkout | "Skipping repository", report kept | Report deleted |
| `klarch init --docs-only` in a subdirectory | Works and creates no repository there | Refused: "git ignores ..." |
| `worktree release`, then `prune --unused-for 0` | Deleted as usual | (its scratch was already gone) |

What changes for an agent: a `klarch` command in scratch is refused by "this directory is in another Git work tree"
where it reached the project before. In such a trial, `init` makes no repository of its own, declares `master` as
base when the empty repository uses that name, and later commits go to the repository of the scratch directory.
`init_repository` names the branch `main`. `git clean -xdff` would still delete it. I did not try the full Rust scaffold there, nor Codex.

## Not examined

The behaviour on macOS and Windows, a real shallow CI, Magit itself, and submodules in a slot.
