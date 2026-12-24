# How work reaches main and crates.io today

Assignment: how does work really get from a branch to main and to a published release, for whom does each
rule and tool matter, and where do instructions, automation and practice disagree? Asked for: steps and what
each protects from; rules nothing enforces, enforcement nobody uses, repeated steps; tests nobody would miss;
external behaviour relied on; defects; then what two design pages state falsely or leave open.

- Tree read: `dcabc64d0` (branch record-migration, 16 commits past origin/main `da1777de8`). origin/main is
  what GitHub runs. The workflows are the same in both.
- GitHub and crates.io read on 24 December 2026, about 09:50 CET. Reads only. Nothing was dispatched, pushed, tagged or published.
- Words used below. **Seen**: I ran it or read the live state. **Read**: a document or source says it.
  **Inferred**: my conclusion.
- Data beside this file: `runs.jsonl` (1,222 runs), `jobs.jsonl` (833 jobs), `prs.jsonl` (186 pull requests),
  `timeline.jsonl` (PRs 98 to 186), `crate-*.json`, `dryrun.txt`, `logs/`, and `stats.py`, `stats2.py`, `stats3.py`.
  `python3 stats.py` prints the counts again from the saved data.

## 1. What matters most

1. **Seven empty crates of removed code are still on crates.io.** `agents`, `claude`, `codex`, `execution`,
   `journal`, `local-state`, `orchestration` (prefix `knowledge-architect-`) hold only 0.0.0. PR 178 removed the
   code on 23 December. Only the owner can delete them. The session told them the same day, naming two as known and five to look for.
2. **The cache cleanup does not clean.** It runs when the pull request closes. The Windows job usually finishes
   later and then saves its cache. All 24 caches of closed pull requests were saved after the close. They take 5.25 of 7.15 GB used, out of 10.
3. **The release's crate list can lose a crate without any check noticing.** I removed `mutate` from the workflow
   and from the test that copies it. All 8 workflow tests passed.
4. **CI on Linux has rarely found a defect in a change**, because sessions run the same gates first. Windows after
   the merge has found most of what was missed: 6 of 88 merged pull requests failed there.
5. **The approval to publish is a promise, not a barrier.** Sessions use the owner's own GitHub login, which can approve, tag and merge.
6. **`release.md` step 1 asks to edit a Status section that README.md no longer has** (removed by `15b1b5e21`).

## 2. From a branch to main

### Steps, for whom, and what each protects from

| Step | Who | Protects from | Held by |
| --- | --- | --- | --- |
| Refresh the main checkout, `worktree feature` | session | Starting from old code or records | Instruction |
| `cargo klarch commits` after each commit and before a push | session | A message or tree that breaks references, and citing a SHA the merge will replace | Instruction. The local gate list leaves it out on purpose, so CI never checks it |
| Changelog entry in the crate, then `generate` | session | A consumer missing a change | `check` judges shape and version. Whether an entry is missing: release review only |
| Push the branch early, without a pull request | session | Losing the only copy | Instruction |
| Rebase on origin/main | session | Reviewing a tree that will not land | Gate `rebased` locally and in `ci.yml`, and the ruleset |
| `cargo --locked x gates --merge-ready` | session | Waiting for CI to find what is found here | Instruction |
| Independent review | session, reader | Defects no gate sees | Instruction. The ruleset asks for 0 approvals |
| Open the pull request once ready | session | CI runs on unfinished work | Instruction |
| `check` on Linux | GitHub | A local tree that differs from the pushed one, a missed gate | Ruleset. No bypass, the owner included |
| `platforms` on Windows | GitHub, then session | Code or tests that only work on Linux | Shows, blocks nothing |
| `gh pr merge --rebase` | session, without asking | | Ruleset and repository setting both allow rebase alone |
| Read the Windows result after the merge | session | A Windows defect found at the release, with nobody remembering the change | Instruction |
| Remove worktree and branch | session | Confusion later | Instruction. GitHub's own branch deletion is off |
| Delete caches | GitHub | Main's caches being evicted | Runs, but too early (defect D1) |

The owner has no required act here. They may ask to see a result first. On 23 December they wrote: "You can merge
without waiting for the platforms job from now on" (transcript c751a0e2, line 7014).

### Live settings (seen)

- One ruleset on main, id 25163071, last changed 19 October: no deletion, no force push, linear history, pull
  request with 0 approvals and rebase alone, required check `check` on an up-to-date branch, `bypass_actors: []`.
- `require_extra_approval_for_unattributed_changes` is true. GitHub's page on ruleset rules says it is on by
  default and has no effect with zero approvals. No action needed.
- Auto-merge is off. No secrets. Actions get a read token by default. Any action may be used and pinning by commit is not enforced.
  `actions/checkout@v5` is the one action the workflows do not pin.
- There is **no rule on tags**. Anyone with write access can push, move or delete `v*`. The only collaborator is the owner.

### What happened, in numbers

All runs since 15 October:

| Workflow | Runs | Result |
| --- | ---: | --- |
| `ci` | 1,033 | 787 skipped (old draft rule), 223 success, 20 cancelled, 3 failure |
| `platforms`, since 2 December | 137 | 86 success, 35 cancelled, 16 failure |
| `cache` | 3 | 1 scheduled, 2 by hand, all success |
| `cache-cleanup` | 29 | all success |
| `release` | 6 | all success at the first attempt |

A run's result hides retries. By job, `check` ran 249 times: 223 success, 20 cancelled, 6 failures.

| Failure of `check` | Reason |
| --- | --- |
| 21 October, init-and-new-component | A test of `init` failed |
| 26 November, 30 November, 1 December | The old job that collected three systems. The one of 30 November was a real Windows failure. I did not trace the other two; that of 1 December passed when run again |
| 10 December, PR 137 | crates.io had yanked `serde` 1.0.229. Nothing in the change was wrong. Repair: a new Cargo.lock |
| 22 December, PR 176 | Process tests of the worker manager. Passed when run again. That code is gone |

Time, successful jobs since 10 December, median, 90th percentile, longest, in minutes:

| Job | Runs for | Waits for a machine |
| --- | --- | --- |
| `check`, Linux | 5.5 / 7.0 / 11.0 | under 0.3 |
| Windows | 17.9 / 22.0 / 23.3 | under 0.6 |
| macOS | 10.4 / 12.6 / 17.1 | 0.1 / 5.1 / 11.2 |

35 macOS jobs of `platforms` never got a machine. 21 of them ended after about 15 minutes. The other 14 ended sooner, which fits a later push cancelling them (inferred).

The 88 pull requests opened since 2 December 18:00 UTC and merged:

- 66 had one `ci` run, 22 had more. In 6 the branch had moved to a newer main between runs (110, 119, 149, 180, 183, 185). A seventh, 134, cannot be told because a commit is gone locally.
- None merged without a green `check` on its head.
- 70 merged within a minute of the green check. Sessions do watch and merge at once.
- 72 merged while the other systems were still running.
- Of all 186 pull requests, 184 merged. 160 was closed and 22 is still open as a draft.
- Median 6 commits. PRs 169, 172 and 162 had 100, 99 and 94, against GitHub's limit of 100.

### How often did each rule change an outcome?

| Rule | Evidence |
| --- | --- |
| Up to date with main | Two sessions found out from the local gate `rebased` on 12 December (15b9dba3 line 1958, f4329053 line 1153). Six more pull requests were rebased after opening. I found no refusal by GitHub in the transcripts |
| Clean tree | The gate failed in two sessions (c751a0e2 line 2732, and one Codex session) |
| Required `check` | Two stops since 2 December, neither a defect of the change under test (see above) |
| Windows and macOS shown, not blocking | 6 of the 88 merged pull requests failed: 106, 125, 131, 162, 170, 177. Fixes followed in 107, 126, 132, 163 and 171. PR 177 failed on code that 178 then deleted. PR 97, just before, failed because `rebased` ran after the merge; `platforms` has not run that gate since |
| Same, found before the merge | PR 108 failed twice on Windows and was repaired first, because the owner asked to open it early |

Two of those six were already red when they merged: 125 (macOS, 43 seconds before) and 177 (Windows, three minutes before, with the owner's agreement).

**Did macOS ever find something Linux did not?** The owner believes not. PRs 125 and 162 both failed on macOS while Linux passed. In 125 the same test
failed on Windows. In 162 `a_worktree_prefix_is_the_path_from_the_top` failed on macOS and passed on Windows. So once, on a pull request.
Dropping macOS there is still consistent with the evidence.

### Caches

- `ci.yml` and `gates.yml` share a key, and main's weekly run fills it. Of 36 green `check` jobs since 14 December 15:00, 11 restored it exactly. The other 25 changed a manifest or the lock and restored an older one.
- The schedule says Monday 04:17 UTC. The one scheduled run started at 11:47 on 21 December.
- 24 of the 33 caches belong to closed pull requests. Three more (0.61 GB) belong to the deleted branch `platforms-without-macos`, from a run started by hand.

## 3. From main to a release

### Steps, for whom, and what each protects from

| Step of release.md | Who | Protects from |
| --- | --- | --- |
| 1, 2. Version in one place, exact pins, lock, changelog headings, `generate` | session | A crate that does not resolve. `check` refuses a number too low for the entries |
| 4, 5. Read the delivered text by hand | session | Adopters receiving references or commands they do not have |
| 6. Ask crates.io for version, crate, owner | session | A publish that stops half-way |
| 7. Package lists by hand | session | Missing or private files in a package that cannot be replaced |
| 8. `cargo publish --workspace --dry-run` | session | A package that does not build from its own files |
| 9. Measurements, three systems by hand, changelog review over the whole range | session, readers | A failure after the tag, a missing entry |
| 11. Compare trees, tag, push | owner, or the session when asked | Publishing a tree nobody reviewed |
| `verify` | GitHub | A tag beside main or with another version |
| `gates` on three systems | GitHub | Publishing something broken on Windows or macOS |
| 12. Approve the environment | owner | Publishing without their word |
| `publish`, one crate at a time | GitHub | Stopping for good after a partial upload |
| New crate: placeholder, publisher, enforcement | owner | Someone else taking the name, and the workflow being unable to publish |
| Removed crate: delete its placeholder | owner | Names held with nothing behind them |

### What happened

- Tags v0.1.0 to v0.12.0. The workflow published 0.7.0 to 0.12.0, six runs, each approved once by `teoboutin`, each at the first attempt.
- `publish` ran for 0.7 to 1.9 minutes. The approval came 19 seconds to 10 minutes after it was asked.
- v0.12.0 is the only release so far with the gates on three systems. The tag was pushed at 12:15 and crates.io had the last crate at 12:44. The macOS job waited 10 minutes for a machine.
- **No partial publish has happened**, so the re-run is reasoned, not tried.
- The owner asked the session to tag and push for 0.11.0 (fcf62d6f) and 0.12.0 (79378b66 line 1696). For 0.12.0 the push went through.
- The placeholders are published with the owner's script in `~/dev/klarch-placeholders/publish.sh`, not with the commands in release.md. The script still lists the seven removed crates, so running it after deleting them would publish them again.

### crates.io today (seen)

- 14 published crates in the workspace. 13 are at 0.12.0. `methodology` is at its placeholder.
- `trustpub_only` is true for all 14, for the seven left over and for `agent-skills`. The configured publisher can only be seen by the owner.
- `knowledge-architect-agent-skills` had real releases up to 0.12.0 and 363 downloads. Its code became `methodology`. Its old entries moved there, so a reader of the repository loses nothing.
  Nothing says what happens to a published crate that is retired.
- No version of any workspace crate is yanked.

### Numbering, changelogs and adopters

- `git show v0.12.0` against today: the released sections of 13 crates are identical. The root file differs only because `agent-skills` entries now stand under `methodology`.
- `Next release` holds major entries, so the next number is 0.13.0 under the project's rule. That minor and major share one number is the open question `a-minor-change-under-zero-x-may-take-the-patch-number`.
- `klarch changelog --from 0.11.0 knowledge-architect` works in a scratch project on the published 0.12.0. It printed about 10,700 words.
- Neighbouring projects pin 0.8.0 (rootpoint), 0.11.0 (ventus) and 0.12.0 (thaum). Upgrading over several versions is normal here.
- Cargo accepted the checker at 0.12.0 beside `gates` at 0.10.0 or 0.11.0 when resolving. I did not build it. This answers part of `nothing-compares-the-pins-of-the-checker-and-its-two-libraries`: resolution does not stop the drift.

## 4. Rules, enforcement and repetition

### Rules nothing enforces

| Rule | What would happen |
| --- | --- |
| `commits` before a push | One session pushed twice before the check and said so (c751a0e2 line 2789). CI does not check it |
| An independent reader | GitHub asks for none |
| Only the owner approves, tags on request | The session's `gh` token is the owner's, scopes `repo` and `workflow`. Environment admins can bypass too |
| Read Windows after the merge | A red run stays unread until the release |
| Released changelog sections never change | `check` does not compare with the tag. I did, with a short shell loop |
| Which change owes an entry | Release review only |
| List of crates in `release.yml` equals the workspace | Nothing (D2) |
| Delete placeholders of removed crates | Nothing. Seven are waiting |

### Enforcement that adds little

- Rebase alone is set in the ruleset and in the repository settings, and linear history is required too. Harmless, and any one can be cited.
- The gate `rebased` in `ci.yml` repeats the ruleset's up-to-date rule. The local one is what sessions meet.
- Path trigger of `cache.yml` on `rust-toolchain.toml`: never fired since it was added.

### Steps that repeat another

- All gates run locally, then on Linux in CI, then again at the tag. For a release add the run by hand on the branch. The local run is what finds things. CI earns its place as proof the pushed tree is the tested one.
- Before a merge: `merge-base`, head comparison and check conclusion, by hand. The ruleset refuses two of the three. Only "is GitHub's head my HEAD?" is not covered by it, and `gh pr merge --match-head-commit` could carry that. I did not try it.
- The merge rules are told in guide.md point 3, in contribute.md and in the comments of `ci.yml` and `platforms.yml`.
- The crate list stands four times: twice in `release.yml`, twice in the test.
- `release.md` step 5 names `cargo klarch --help` twice in one sentence.

## 5. Tests nobody would miss

I judged these by reading them. I removed none.

| Test | Why | Suggestion |
| --- | --- | --- |
| The six in `tools/xtask/tests/workflows.rs` that compare a whole workflow with a copy | They fail on every deliberate edit and pass when both copies are wrong (shown, D2). 24 of the 50 commits touching workflows also edited this file | Keep the facts with a consequence: no other job named `check`, the same gates command, one cache step, `publish` needs `gates`. Drop the copies |
| `gates_flags_parse_and_default_off`, xtask `main.rs` | Tests that clap parses flags and refuses unknown ones. A comment points at parsers that no longer exist | Remove |
| `a_release_after_the_largest_number_is_a_finding`, `bump.rs` | A version number of 18446744073709551615 | Remove |
| `a_symlinked_cargo_toml_is_read_alike_…`, `changelog_checks.rs` | A crate manifest that is a symlink and is also excluded. I know of no project like that | Look at why it was added, then likely remove |
| `an_assembled_path_a_register_index_takes_is_refused` | Someone would have to name an issue index as their changelog | Same |
| `the_entry_is_relative_and_forced`, `checkout.rs` | Compares a configuration line with itself. The other two tests there check the effect | Weak. Keep only if `force` guards a known incident |

Worth keeping although they look odd:

- `every_crate_under_crates_declares_include`. Without it a crate would publish its fixtures and design pages, for good.
- The two in `line_endings.rs`. Windows line endings have broken tests here (PRs 108 and 131).
- `no_workflow_but_ci_names_a_job_check`. A second job of that name could satisfy the ruleset.
- `every_workspace_target_reads_the_variable…`. My own trial met the refusal it supports.

## 6. External behaviour relied on

| Behaviour | Seen or read | Note |
| --- | --- | --- |
| Rebase merge gives new SHAs, drops empty commits | Read, in the design's account of a probe | Not repeated |
| At most 100 commits in a rebase merge | Read. PR 169 merged with exactly 100 | Going over it not tried |
| A required check is matched by name | Read, still on GitHub's page | |
| A run by hand satisfies no required check, and only the latest suite counts | Read, still present | Both sentences are in `troubleshooting-required-status-checks.md`. The grounding says "the same troubleshooting page" after naming two, which sent me to the wrong one |
| No run starts while a pull request conflicts | Read, still present | |
| A job nobody picks up is cancelled after 15 minutes | Seen, 21 times | Not in grounding. release.md describes the result, not the delay |
| Schedules may start hours late | Seen once, 7.5 hours | Not in grounding |
| A schedule stops after 60 idle days | Read, still present | |
| Caches are dropped after 7 days or above 10 GB | Read, still present. 7.15 GB used now | |
| A cache saved after the pull request closed stays | Seen, 24 times | Not in grounding |
| A bare `rebase --continue` drops lines that start with `#` | Seen with git 2.53.0 | Agrees with the design |
| crates.io limits: 5 new crates then 1 per 10 minutes, 30 updates then 1 per minute | Read, same numbers in today's source | Trusted publishing is outside these limits, read in November's source |
| Deleting a crate: 72 hours, or one owner, few downloads, no dependents | Read, both conditions still in the source | The seven have 2 downloads each |
| Trusted publishing alone can add versions | `trustpub_only` seen true. The refusal of a token not tried | |
| `cargo publish --workspace` orders crates and leaves xtask out | Seen in a dry run with cargo 1.98.0, 38 seconds | A version that exists is a warning in a dry run. Its effect in a real publish is not established |

`docs/grounding/github-actions.md` and `crates-io-publishing.md` are otherwise current for every quotation I looked up.

## 7. Defects

**D1. Cache cleanup runs before the caches exist.** Compare
`gh api 'repos/teoboutin/knowledge-architect/actions/caches?per_page=100'` with the closing time of each pull request:
24 of 24 were saved later. PR 186 closed at 23:18 and its Windows cache came at 23:35. At this rate main's caches can be
evicted, which is what the cleanup is for. The caches of a run by hand on a branch are never cleaned at all.

**D2. The published set is not checked against the workspace.** In a slot, delete `knowledge-architect-mutate` from both
loops of `release.yml` and from both in `workflows.rs`. `cargo test -p xtask --test workflows` passes. In a release `verify` would pass, and
`publish` would then fail at `knowledge-architect`, which pins `mutate` at the new version, after 12 uploads (inferred). Today both loops agree with
`cargo metadata` and their order is right. The issue `the-publish-order-is-spelled-by-hand` knows about the order. It rules out a test that
compares lists. A test against `cargo metadata` is a different thing.

**D3. Seven placeholders to delete.**
`curl -A check https://crates.io/api/v1/crates/knowledge-architect-journal` and the six others. Take them out of the owner's `publish.sh` first.

**D4. release.md step 1 names a section that does not exist.** `grep -n Status README.md` finds nothing. Step 10 and the last line of the page still rely on it.

**D5. A yanked dependency can stop every merge.** `a_project_written_by_init_rust_builds_and_checks` resolves a new project without our lock, offline.
On 10 December CI failed until Cargo.lock moved off the yanked `serde`. The message does not say so. An adopter running `init` that day would have got the newer version, so the test did not report a problem of theirs (inferred).

**D6. Two runs of `cache.yml` cancel each other.** Its group is `cache` for every branch, with `cancel-in-progress`. A release run started by
hand during the weekly run cancels it, or the reverse. Read in the file, not seen to happen. The group could include the branch.

**D7. The watch command can wait for ever.** Its first loop ends only when GitHub's head equals the local HEAD and a check exists. An amended commit
that was not pushed, or `gh` logged out, loops with no message. Read, not run. The owner said on 23 December "I suspect your pr watch tool is flawed", but that was
about a harness subscription that did not report the Windows failure. The command in contribute.md watches `ci.yml` alone and would not have reported it either.

**D8. A comment gives a false reason.** `ci.yml` says a push trigger "bills every push to an open pull request twice". The repository is public, and the design itself says its runner time is free.

## 8. The two design pages, read last

### False or out of date today

| Subject | Statement | Today |
| --- | --- | --- |
| `weekly-cache-fill-on-main` | The cleanup deletes a closed pull request's caches "so they do not compete with main's" | They do. 5.25 of 7.15 GB (D1) |
| `publish-after-merge` | "main states the new version from the merge until the publish" and that is a cost | README.md names no version any more. Only the manifests do |
| `placeholder-at-the-merge-of-its-crate` | The README of a placeholder "holds by construction", and a removed crate is deleted | Seven say a next release will publish them. None will |
| `new-crate-placeholder` | The placeholder is made from the template in release.md | The owner uses a script outside the repository |
| `owner-pushes-the-release-tag` | The harness refuses the push, one release showed otherwise | Two releases now went through when the owner asked. The refusal was seen once, at 0.10.0 |
| `no-operation-loses-content`, `history-edited-only-with-a-clean-tree` | Nothing may ever be lost | The owner replaced this for the Git tools (Q1493). The migration plan already says so |
| `history-edited-only-with-a-clean-tree` | A history edit writes over uncommitted content | Git refuses for an edited tracked file. Recorded in the plan. I did not repeat it |

I found no false statement in `main-is-guarded-by-a-ruleset`, `rebase-merge-alone`, `one-required-context`,
`other-systems-on-each-pull-request`, `release-platform-check`, `owner-word-mechanism`, `publish-credential` and `adopter-upgrades`.
`other-systems-on-each-pull-request` counts 31 macOS jobs without a machine over its own window. I count 35 since 2 December. Both can be right.

### Describes nothing that exists, or nothing that happened

- `partial-publish-rerun` tells how a stopped publish is completed. It has never been needed. Say so.
- `ci-trigger-shape` spends most of its length on draft pull requests. One of the 186 pull requests is a draft now (22, open since autumn), and the draft rule left the workflow on 2 December.
- `version-lockstep` calls the growing list of crates without changes "the evidence that reopens this head". Nobody records that list anywhere I found.
- Many "nearest rival" passages (saving caches on main only, one required check per system, a permission rule for the tag) argue against
  options that I found nobody proposing. I did not search the history of each. The history investigator can settle that.

### Questions a contributor has that they leave open

1. My pull request is green on Linux and red on Windows. May I merge? Practice and the owner say yes. When not?
2. Windows is red after my merge. How soon must I repair it, and does it stop the next merge?
3. CI failed on something I did not touch. How do I tell a yanked crate or a flaky test from my own defect?
4. My branch has 95 commits. What now?
5. What do I do with a published crate, not a placeholder, that we retire?
6. Which of these rules does GitHub enforce and which rest on me? No page says it in one place.
7. Who are the approval and the tag rule protecting us from, when a session holds the owner's login? `owner-word-mechanism` answers it, but late and under another title.
8. What does a release cost in time? About half an hour from tag to crates.io for 0.12.0, of which 10 minutes was waiting for macOS and 9 for the approval.
9. When do we release at all? Nothing says what makes one due.

## 9. Not established

- The configured trusted publisher of each crate. Only the owner can read it.
- Whether `gh pr merge` was ever refused. I searched transcripts for the usual messages and found none, but the harness cuts long outputs.
- Causes of the `check` failures of 26 November and 1 December.
- Behaviour of a real `cargo publish --workspace` when some versions exist.
- I did not run the full test suite or the gates. `cargo klarch check` fails on this branch with 207 findings, which the migration plan expects.
- How often sessions really read the Windows result. The command appears in 76 sessions, which includes sessions that only read the instruction.

The slot is clean again. I left the scratch project `adopter/`, a trial repository `rebase-trial/` and copies of two files here.
