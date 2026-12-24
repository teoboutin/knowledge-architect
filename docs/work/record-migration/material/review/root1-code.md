# Correctness review: workflows, their tests, the waiting command (5a9228a76..016848da7)

Fresh context. I received one message of the owner ("Q1505 yes thanks exactly what I had in mind") and the
project instructions, and no conversation about the work. GitHub was only read. All edits were made in slot 2
and undone (`git status` clean at 016848da7).

## Findings, most consequential first

### F1. Defect: the waiting command exits 0, "The check passed", for a cancelled run
`.knowledge-architect/handbook-src/integration.md`, last loop, and the same text generated in
`handbook/methods/contribute.md`. `gh run watch --exit-status` exits 1 for every conclusion but success. The
command then takes its verdict from `gh run view "$id" --exit-status`, which exits 0 for `cancelled` and `skipped`.
- Shown with the real gh 2.107.0 on the real run 51390895020 (`ci`, cancelled): watch 1, view 0, and the tail
  of the command exits 0. A real failed run gives 1.
- Ordinary cause 1: a second push while the watch of the first runs. `cancel-in-progress` cancels the first; 20 `ci`
  runs of this repository ended so. Its watch then reports a pass.
- Ordinary cause 2: `check` hangs past `timeout-minutes: 30`. GitHub's docs (workflow-syntax,
  `jobs.<job_id>.timeout-minutes`) say it "automatically cancels" the job. Then the wait on the *current* head says
  "passed". From the docs only: no `ci` run here has reached its limit.
- Consequence: a false statement to the session. The merge itself is still refused by the ruleset, which wants
  `check` successful. The fallback existed in the old one-liner, but the table "0 | The check passed" is new, and
  the separate read of `conclusion` == SUCCESS was removed, so nothing before the merge corrects it now.
- Possible repair (not tried): decide on `gh run view "$id" --json conclusion -q .conclusion` being `success`.
- The grounding line "`gh run view <id> --exit-status` gives the verdict of the run itself"
  (docs/grounding/github-actions.md, "What `gh` answers in a script") needs the same correction, and so does the
  advice "Ask for the run's own result" in reaching-main.md if read as that command.

### F2. Defect: the wait still has no end in two cases
The last `until` loop has no limit; only the search for the run has one.
- **Two `ci` runs on one head.** The query prints one id per `check`, and `$id` becomes two lines. Real gh answers
  HTTP 404 to both `watch` and `view`, so the status never reads `completed` and the loop goes on for ever (3,119 rounds
  in my 15 s trial with an instant `sleep`). That the rollup lists both was read on PR #89, whose head carries two
  `check` entries of workflow `ci`, from runs 46044647683 and 46044651743. 94 heads have two `ci` runs, those I
  looked at from the former draft/ready trigger. Today it takes closing and reopening a pull request without a push
  (`reopened` is a default type). I infer that; I did not look for a case since the trigger changed.
- **`gh` fails for good after the run was found** (login expired, network gone): same endless loop.
Taking one id (the latest) and bounding the second loop would address both.

### F3. Gap in the tests: mistakes that let a merge or a release through unchecked
28 mutations, applied one at a time, `cargo test -p xtask --test workflows` (`mutate.py`, `mutations-new.txt`,
`mutations-old.txt`). 7 are caught now. All 26 that apply to the old files were caught by the old tests, which is expected of
whole-file copies and is no argument by itself. I searched crates/ and tools/ for another test that reads
`.github/workflows` and found none. I judged the effects from GitHub's documented behaviour and did not run them there.

Worth catching, in my judgement:
| Mutation, survives now | Consequence |
| --- | --- |
| ci.yml `check`: `if: ${{ !github.event.pull_request.draft }}` | A skipped job reports success, so a merge needs no CI. This project had that very condition: 787 of 1,033 runs skipped. |
| ci.yml `check` or its gates step: `continue-on-error: true` | A red gate reports green. The only blocking check is void, silently. |
| gates.yml: `continue-on-error: true`, or `if:` on the gates step | The release's gates pass whatever happens. |
| release.yml: `"macos-latest"` dropped | A version is published unchecked on a promised system. No pull request runs macOS, so nothing else shows it. |
| release.yml `publish`: `if: ${{ always() }}` | Publish no longer depends on the gates. The test `a_release_publishes_after_the_gates_...` passes although its name says otherwise. The owner's approval remains. |
| ci.yml: `paths:` under `pull_request`; `name:` or a matrix on `check` | `check` is never reported and pull requests wait for ever. |
| platforms.yml `gates`: `name: check` | A second job reports as `check`. `ci_yml_alone_reports_the_check_a_merge_waits_for` reads keys only, while its doc says GitHub matches the name. |

The last two rows are inside what the new tests' own comments claim to protect. A small check could cover most of it:
the job `check` has no `if`, `continue-on-error`, `name` or `strategy`; no job elsewhere has `name: check`; gates.yml
and `publish` have no `if`/`continue-on-error` that changes the verdict; release.yml names the three systems.

Survive too, and I would leave them: `needs: verify` off `gates` (wasted minutes); cache.yml without Windows (slower
builds); the clean-up's filter (a cache is rebuilt); the checkout `ref` lines. In between: `|| true` on the ancestry
check, and `publish` checking out `main` instead of the tag. Both need an odd edit, and the owner's approval comes after.

The removed flag-parsing test: no loss I can find. It tested clap, and CI passes the flags itself.

### F4. Limit of the crate-list test: two dependencies `cargo publish` refuses pass it
The order rule itself is right (Q4). Not caught, each tried with `cargo package --no-verify` (cargo 1.98.0):
- a *normal* dependency with no version. The test skips every `req == "*"`, while its comment speaks of
  development dependencies. Cargo: "all dependencies must have a version requirement specified".
- a dependency, of any kind, with a version on a workspace crate that is `publish = false`. `position` is `None`,
  so it is ignored. Cargo: "no matching package named `zz-private` found".
Either stops a release half-way, the failure the test's doc names. Release step 8 (`cargo publish --workspace --dry-run`)
should show both before, so this is low. Limiting the skip to `kind == "dev"` and failing on an unlisted
workspace dependency would close it. Today's manifests have neither.

### F5. Risk, not demonstrated on GitHub: a false exit 3 just after resolving a conflict
The command reads `mergeable` without checking that it belongs to your head. After a rebase that resolves a
conflict, if GitHub still shows the old head with CONFLICTING at the first look, it exits 3 at once (fake `gh`, case
`stale-conflict-of-old-head`). Asking for `headRefOid` in the same query would settle it. How long GitHub
keeps the old answer needs a push to measure. The old command had this too.

### F6. Small
- cache-cleanup.yml says "With `pipefail`, a listing that fails stops the step". There is no pipe in the script; `-e`
  stops it, which the default shell has too. The behaviour is right, the reason is not.
- `gh cache delete "$id" || true` also hides a refusal. With HTTP 403 on each delete the job is green and nothing is deleted
  (tried). The message is in the log only. The old file did the same. The permissions declared now are the right ones.
- The clean-up also deletes caches of tags, which neither its comment nor `weekly-cache-fill-on-main` mentions. See Q1.
- Exit 4 is also what a failed login or network gives, with "Did you push it?" after 15 minutes. The table says
  "no pull request, or no run".

## Answers

### Q1. Clean-up: sound in ordinary use
I ran the step's real script with the real `gh` against a local stand-in for the API.
| Case | Result |
| --- | --- |
| Normal | Keeps main, an existing branch (with `/` and `.`), an open PR. Deletes closed PRs, gone branches, `mainx`, `refs/pull/2` beside open 22, and tags |
| No open PR; no cache | Correct, exit 0 |
| Listing fails, also on page 2 | Exit 1, nothing deleted |
| Branch listing succeeds but is empty | Deletes main's caches. GitHub would have to answer 200 with no branch while main exists; I see no ordinary way |
- Real listing today, deletes stubbed: it would delete 27 caches (24 of closed PRs, 3 of the gone branch
  `platforms-without-macos`) and keep main's six.
- Permissions: `actions: write`, `contents: read` and `pull-requests: read` match the four calls.
- Races: caches are listed last, so a cache of a branch or PR created after the first listings would have to be saved within
  seconds. A Windows job that ends after the clean-up is handled at the next push, as intended. Two clean-ups at once only
  meet `|| true`. A reopened PR rebuilds from main's cache.
- Merge pushes: the rebase merge is made with a user's login (`mergedBy` teoboutin on the last five), which starts `push`
  workflows. GitHub withholds events only for pushes made with `GITHUB_TOKEN`, and nothing here merges with it. I could not observe
  it: no `push` run on main exists yet, only tag pushes.
- Tags: deleting a tag's cache costs little. A failed job saved none, and a re-run falls back on main's.
- Release branch: its caches stay while the branch exists.

### Q2. `verify`: right for every real tag
Run from the file under `bash -eo pipefail`: v0.12.0 accepted; v0.13.0, v0.12.0-rc.1, v0.12, v0.12.00 refused; one crate
at another version refused and named; a broken Cargo.toml exits 101. All 14 published crates have `publish: null`, xtask `[]`.
The tag is used as a pattern, so `.` matches any character. For plain three-part tags the lengths and dots must agree, so
no wrong one passes. Only malformed tags do, such as v0.1.2.0 for a version 0.112.0. Not worth a change alone.

### Q3. See F3.

### Q4. Order test: yes, for order
It reads the real package name and all kinds. Listed too late, each of these fails the test: a versioned development
dependency, a versioned build dependency, and an optional, renamed, Windows-only one. Cargo does need them: packaging
failed with a versioned dev or optional build dependency missing from crates.io, and passed with a dev dependency without version.
See F4 for what it leaves out.

### Q5. Waiting command, fake `gh` and instant `sleep`
| Case | Exit |
| --- | --- |
| Passes; head known at the 4th look; head known before its check | 0 |
| No pull request | 4 at once |
| Head never known | 4 after 90 looks |
| Conflict | 3 |
| Run fails; watch errors, then the run fails | 1 |
| Watch errors twice while running, then passes | 0, watches again |
| Watch errors as the run completes well | 0 |
| **Cancelled** | **0, wrong (F1)** |
| **Two runs on one head; gh down after the run is found** | **never ends (F2)** |
| Old head still CONFLICTING | 3 at once (F5) |
The generated page holds the same command as its source. The ruleset read from GitHub has strict status checks, `check`
required and no bypass, which supports "GitHub refuses the merge unless ...". `gh pr merge --match-head-commit` exists; I did not merge.

## Not established
- Nothing ran on GitHub: neither the workflows, nor the mutated YAML, nor a delete with the job's token.
- `cache.yml`'s group `cache-${{ github.ref }}` was read only. It separates a release branch from main as intended.
- A first version of the Q5 trial contained an `rm -rf` of my own scratch directory and was refused by the harness. I ran a
  version that deletes nothing instead. My trial files remain in this directory.
