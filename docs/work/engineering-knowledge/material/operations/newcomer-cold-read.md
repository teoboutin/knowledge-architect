# Integration cold read of newcomer path

Operation `6538a9e666906aa662760b3834fecdb6`, 2026-12-21. The reports as the worker manager kept them, saved before its removal.

## Reader 1

Claude at 9b9f33115, compared with 4a55080fe.

# Cold reading: bounded history issue, from AGENTS.md to merge

**A new session can take a history issue from AGENTS.md to merge.** I found no blocker for an ordinary fix. One instruction gap should be settled before relying on this route: commits rewritten after their first check are never checked again. I reproduced this.

## Findings

### 1. Rewritten commits escape the message check (demonstrated, integration risk)

**What the instructions say**
- `guide.md:133` says to run `cargo klarch commits` after each commit, "while it is still HEAD".
- `guide.md:183` says a commit is pushed only after that check has passed on it.
- Point 3 then requires a rebase, and point 2 offers `history reword` for older commits. Both create new commits that were never HEAD when checked.
- Neither the guide nor Contribute says what to run afterwards. The guide says only that the gates omit the range check.

**Reproduction in a scratch clone**
1. I made two commits, each passing `cargo klarch commits`. The first message cited `issue@history@whether-reword-checks-a-message-is-utf-8`.
2. I closed that issue on the simulated main.
3. `cargo klarch history move-commits --onto origin/main` planned and applied cleanly.
4. `cargo klarch commits` passed, judging HEAD alone. `cargo klarch check` passed too.
5. `cargo klarch commits origin/main..HEAD` failed on the first commit with a dangling reference. It took 2.5 seconds.

**Consequence**
- The bad message can reach main, where history is never rewritten. The base revision's `commits` gate would have caught it, and commit 9b9f33115 removes that gate.
- Concurrent work that closes issues makes this plausible in ordinary use.

**What the owner accepted**
- Q1332–1334 approved removing the gate, keeping the check before each push, and deferring checks with each commit's own checker.
- The proposal said commits are already checked "as we produce them". In the exchange I read, nobody mentioned rewritten commits.
- `design@xtask@checking-contribution-history` accepts the risk of a *missed* check. Here the contributor misses nothing.

**Possible repair, to assess separately:** after a rewrite, run the range over the rewritten commits. That suits a short branch. On a branch that changes the checker, like this one, older trees would still fail, so the instruction needs that exception.

### 2. The checker's design still promises the removed safeguard (demonstrated, same cause)

- `crates/knowledge/check/docs/design/commit-messages.md:44` says the gates and CI run the range check before any merge, "which is where the guarantee lies". The passage on pipes repeats that this check "guards it either way".
- `crates/git/docs/open-issues/a-shallow-clone-shortens-the-range-commits-judges.md:60` relies on the same guarantee.
- That holds for the consumer default but is now false in this repository, and neither passage mentions the local exception.
- A session investigating commit messages could conclude that finding 1 cannot happen.

### 3. Some pointers name a root `CLAUDE.md` that does not exist (demonstrated, already in the base)

- **On the history route:** `reword-names-no-citation-of-a-subject-it-rewrites.md:13` cites "root `CLAUDE.md`, `## Git` point 5". The Git section is now in `guide.md` and has three points. The rule is in point 1. The issue also cites the correct design subject, so a reader can recover.
- **In CI:** `.github/workflows/ci.yml:15` sends readers to the same missing file for the merge procedure, which is now in Contribute.
- **On this machine:** the principal checkout's `local.md`, which AGENTS.md tells sessions to read, also names `CLAUDE.md`. It still uses the old `milestone@plans@history-commands` citation too. It is the owner's uncommitted file, so merging won't fix it.

This is cheap to fix and need not block integration.

### 4. Adding `CLAUDE.local.md` would hide AGENTS.md from Claude Code (risk, not active now)

- `.gitignore` describes `CLAUDE.local.md` as the owner's local instructions, loaded at launch.
- Claude Code's [memory documentation](https://code.claude.com/docs/en/memory.md) says it reads AGENTS.md by default only when neither `CLAUDE.md` nor `CLAUDE.local.md` exists in the working directory or above it.
- I found neither file at the principal root, and version 2.1.354 is above the documented 2.1.277 minimum. The route should therefore start correctly today. I did not observe a fresh interactive session loading it.
- If someone adds that file, sessions silently lose the whole route. A note in `.gitignore` or `setup.md` would preserve this.

### 5. The documented gate redirect fails in a new worktree (demonstrated, minor)

`tools/xtask/README.md` suggests `cargo x gates > target/gates/run.txt 2>&1`. In a fresh worktree `target/gates/` does not exist, so the shell fails before the gates start. The error is obvious and easy to work around.

## What held up

| Step | Result |
| --- | --- |
| Finding an issue | `cargo klarch issues` and `show` gave the issue, its design and its incoming references. |
| Choosing work | The UTF-8 issue planned for the smoke test is self-contained. It has a reproduction, a real open choice and no stale pointer. |
| Following `path@…` citations | `show` opens the file, although AGENTS.md's citation table omits this form. |
| Paths and worktrees | The principal, feature worktree and pool slot roles are distinct. The help for `worktree feature` matches the instructions. |
| Rebase | The plan, apply, backup and undo output matched the guide. |
| Review | The documented `operation start` preview worked and selected the right commit. |
| Merge and cleanup | Contribute covers the rewritten commit identities and says when `git branch -D` is needed. |

**Guesses that are reasonable freedom:** which review roles to use, and whether to warn or refuse in the UTF-8 issue. The design method correctly sends a consequential choice like that to the owner.

## Coverage limits

- I did not run the full gates, launch a paid worker, or exercise push, pull request, CI watch or merge. I only read those commands.
- I did not create a feature worktree from the principal checkout, because that would write shared references.
- I formed findings 1 and 3–5 before reading the owner discussion. I used it to check what had been accepted for finding 1.
- I read only the journal's worker list and a few searches, not the earlier reports, so some of this may already be known.
- I made no edits in the assigned checkout. The scratch clone is deleted and nothing is still running.

Sources: [Claude Code memory documentation](https://code.claude.com/docs/en/memory.md)

## Reader 2

Claude at e6bca9049, compared with 9b9f33115.

**The repair holds, and I found no remaining integration blocker.** My first two findings are resolved. The one new risk is that this PR leaves room for only one more commit.

## Earlier findings

| Finding | Status |
| --- | --- |
| Rewritten commits escaped the message check | **Resolved.** `guide.md` now requires `cargo klarch commits origin/main..HEAD` after a rebase, and a shorter range after a smaller rewrite. |
| Checker design promised the removed gate | **Resolved.** `commit-messages.md`, the check README and the shallow-clone issue now separate the consumer default from this repository's exception. |
| Pointers to a missing root `CLAUDE.md` | **Resolved** in the history issue and `ci.yml`, and also in xtask's design. |
| Gate output redirect failed in a fresh worktree | **Resolved** in the instructions, which now create the directory first. I did not run the full command. |
| `CLAUDE.local.md` would hide AGENTS.md from Claude Code | **Still open, not active.** `.gitignore` still presents that file without a warning. This can wait. |

**Rewritten commits.** The new command is the one that caught the dangling reference in my earlier reproduction. No Rust source changed between the two trees, so that result still applies.

The guide also covers branches that change the checker: check each span at its last revision, with that revision's checker. A contributor still has to find where the spans divide, which is reasonable freedom. `design@xtask@checking-contribution-history` gives the reason, including the closed-issue case.

**Removed issue.** Deleting `whether-stricter-checker-changes-are-rare-in-this-repository` is justified. The premise it questioned is gone from the design, and the record check finds no dangling reference.

## GitHub limit

GitHub's documentation confirms the [100-commit limit for rebase merges](https://docs.github.com/en/repositories/creating-and-managing-repositories/repository-limits). Contribute puts the count before the gates and review, which is early enough to act on.

**Risk: this branch has 99 commits.** Contribute says to "leave room for review repairs", but two separate repair commits would make the PR impossible to rebase-merge. Fold repairs into the final commit, e6bca9049, which is not one of the 96 study revisions. Then recheck it before pushing. Folding into an earlier commit would change the study trees after it.

## Checks on the grouped history

- **Study revisions:** all 96 listed revisions match a new commit by both exact tree and title. No titles are duplicated.
- **Other commits:** the remaining three are two whose trees match original commits, plus the new final commit.
- **Dropped commits:** none of the 99 is empty, so GitHub's rebase should not drop any. There are no merge commits.
- **Evidence lookup:** every unambiguous original-branch hash cited in the final tree is in `revisions.txt`. No new commit message cites one.
- **Original branch:** `origin/engineering-knowledge` contains the previously reviewed revision, and its tip tree is identical to this candidate's.
- **Current tree:** `cargo klarch check` passes, `cargo klarch commits` passes on HEAD, and regenerating the handbook changes nothing.

## Coverage limits

- I left the grouped-span checks to you and did not run them. They matter here because CI checks only the final tree.
- I did not rerun the full gates or test the PR, CI watch or merge.
- I did not review the three new model issues beyond reading them, or consult the journal this time.
- The machine's `local.md` had stale `CLAUDE.md` and milestone references when I last read it. It is the owner's uncommitted file, so this PR cannot fix it.
- I left no edits in the checkout, and nothing is still running.
