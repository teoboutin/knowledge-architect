# Interactions across the engineering knowledge branch

Operation `fd130baa6d95874e29826b798afa2d0d`, 2026-12-21. The reports as the worker manager kept them, saved before its removal.

## Reader 1

Claude at 9b9f33115, compared with 4a55080fe.

The contribution works as integrated: I found no defect in the knowledge model, checker, query or handbook that should block the merge. **The merge procedure will block it, though.** The branch has 248 commits, GitHub caps rebase merges at 100, and rebase is the only merge method this repository allows.

## Merge risks

### 1. The branch can't merge as one pull request (blocker)

**Evidence**
- GitHub's limits page says "Rebase and merge" is limited to 100 commits. Its workarounds are a merge commit, a squash, or smaller PRs.
- `gh repo view` shows merge commits and squashes are disabled here. `design@knowledge-architect@rebase-merge-alone` explains why.
- `git rev-list --count 4a55080fe..HEAD` gives 248.
- The largest of the last 100 merged PRs is #169, with exactly 100 commits.
- I found no mention of the limit in the journal, in `reaching-main.md`, in the recent owner exchange (native lines 91000 onwards), or in Contribute, which ends with `gh pr merge <branch> --rebase`.

**Consequence:** the session could finish review and CI, then fail at the last step. Squashing isn't a safe way out: Contribute warns that combining commits can lose plan documents.

### 2. Splitting it at 100 and 200 fails CI on the first two PRs (demonstrated)

Only the last commit, `9b9f33115`, removes the `commits` gate from this repository. A PR ending earlier still runs that gate over its whole range. I built each split point's own checker in a scratch clone:

| PR tip | `check` | `commits` over its 100 commits |
| --- | --- | --- |
| 100, `01f78b862` | passes | **85 fail** |
| 200, `e5cbf72d4` | passes | **50 fail** |

- **Possible repair (untested):** put the gate removal at the start of the first PR. The owner has already approved that removal (Q1332). It may conflict in the documents it edits, and any reordering needs its own check.
- **Still open:** I didn't run Clippy, the documentation build or tests at those two tips.
- **After each merge:** GitHub rewrites the commits, so the rest must be rebased before the next PR.
- **For the owner:** this turns one integration into at least three. Main would also sit at intermediate handbook states between them, so the smoke-test session should start only after the last one.

## Findings in the contribution

### 3. A principle opened by citation loses its area's qualifications (demonstrated; low severity today)

**Case:** in a trial project, the design map's introduction said "All times are UTC".

| Reading | Shows the qualification |
| --- | --- |
| `show design@demo@compare-loading-runs` | yes |
| `show principle@keep-originals`, declared inside that subject | no |
| Generated `docs/principles.md` | no |

- **Where:** `Foundations::reading` in `crates/knowledge/model/src/foundations.rs` prints the host subject but no introductions.
- **Expectation:** the Recording method tells authors to put shared qualifications in those introductions. It promises delivery only for design subjects, and `design@knowledge@reading-in-context` doesn't mention declarations.
- **Consequence:** an author can follow the method and still have a principle read without its limits.
- **Current impact:** I saw no declaration in this repository that is misleading because of this. Either deliver the context, or tell authors that a declaration must stand alone.

### 4. Tag order matters, but the error doesn't say so (demonstrated; minor)

- `### Clock` followed by `assumption:one-clock` then `tag:warning` fails with "misplaced or unsupported marker assumption:one-clock". Reversing the two markers passes.
- The Recording method says a heading can "also end in" a tag, which suggests the failing order.
- Until it is fixed, `show` refuses that component's design register, and all principles and assumptions.

## Later release work
- **Contradictory migration note:** `CHANGELOG.md` retires `shape = "directory"`, but the `klarch generate` entry still says "directory entries still require their README".
- **Misleading upgrade advice:** on a v0.12.0 project, the checker treats `docs/plans/milestones` and `specs` as badly named plans and says to "rename the directory". The changelog says to move each continuing plan and remove those homes. Following the checker would turn a whole collection into one plan.
- **Already on the roadmap:** generic path lookups that miss callers, and exploring a broken record. I agree the second can wait, because `check` reported every broken record I tried.

## What held up
- **New projects:** `init`, nested components, the project map, empty registers, and a first issue and plan all work.
- **Nested areas:** full paths, reading order and renaming an area work. Unlisted areas and numbered map rows are reported.
- **Declarations:** reliance across components, applicability conditions and both generated collections agree. Deleting a finding that others rely on is reported.
- **Protection of older work:** a hand-written `docs/principles.md` is never overwritten, even with `--fix`. Entries left in the retired principle and assumption directories are reported.
- **Staged changes:** `check --staged` and `generate --staged` agree.
- **Plan evidence after commit IDs change:** all 94 branch commits cited in the plans appear in `revisions.txt`. No subjects are duplicated and no commit is empty, so lookup by subject will work. No commit message cites a branch commit.
- **Checks:** `cargo klarch check` and `cargo klarch commits` pass at HEAD. So do the tests for the model, query, check, create and methodology crates.

## Coverage and limits
- **Upgrade trial incomplete:** I built v0.12.0 and tested the first diagnostics and register cleanup. The command that would have finished the conversion was denied by the permission mode, so a full upgrade is unverified.
- **Custom registers:** my trial manifest was invalid, so I relied on earlier review 2330 for these.
- **Not run:** the full gates, MCP, paid workers, and Windows or macOS.
- **Prose:** I sampled the migrated design text and did not review it all.
- **State:** I made no source edits and left nothing running. Trial files remain in `/tmp/tmp.F6c8QkP4Dr` and can be deleted.

Sources:
- [GitHub repository limits](https://docs.github.com/en/repositories/creating-and-managing-repositories/repository-limits)
- [Enterprise Server 3.21 repository limits](https://docs.github.com/en/enterprise-server@3.21/repositories/creating-and-managing-repositories/repository-limits)

## Reader 2

Claude at 9b9f33115, compared with 4a55080fe.

# Integration readiness review: `9b9f33115` against `4a55080fe`

**Not ready to merge as one pull request.** The final tree is sound in the checks I ran. The blocker is the merge route: this repository allows only GitHub rebase merges, which GitHub limits to 100 commits, and the branch has 248.

## Merge blocker

### 1. The only allowed merge route cannot take 248 commits

**Evidence**
- `git rev-list --count origin/main..HEAD` gives 248.
- The repository settings have squash and merge commits off. The active `main` ruleset allows only `rebase`, requires linear history and has no bypass actors.
- GitHub documents that "Rebase and merge" is [limited to 100 commits](https://docs.github.com/en/repositories/creating-and-managing-repositories/repository-limits). Its alternatives are a merge commit, a squash or several pull requests. The first two are disabled here.
- Among the last 100 merged pull requests, the largest is #169, with exactly 100 commits.

**Consequence:** following Contribute would lead to a green CI run and then a refusal at `gh pr merge --rebase`. The journal discussion I read mentions the commit count but not the limit.

**Uncertainty:** I did not open a pull request to provoke the refusal. The evidence is the documentation plus the live settings.

### 2. A plain split also fails, because the gate removal is the last commit

Each slice runs the gate list in its own tree, so earlier slices still run `commits`. I built the checker at two cut points and ran the range check:

| Slice tip | `check` | `commits` over the slice |
|---|---|---|
| Commit 100, `01f78b862` | passes | **85 of 100 commits fail** |
| Commit 200, `e5cbf72d4` | passes | **50 of 100 commits fail** |

I tested only these two cut points, and ran no other gates there. CI's `check` job would fail on both.

**Options for the owner**

| Option | What to watch |
|---|---|
| Land the gate removal first, then slices of at most 100 commits | Keeps the history. The commit needs adapting to the older file layout. Each slice tip must pass every gate, and the remainder is rebased after each merge. |
| Consolidate to 100 commits or fewer | Contribute requires checking that saved plans and reports can still be retrieved. `revisions.txt` maps hashes to subjects, so folded subjects would break that route. |
| Temporarily change the ruleset | Departs from the recorded rebase-only and linear-history decisions, so it needs the owner's explicit word. |

Moving the gate removal first looks least destructive. I have not tried that reordering.

## Worth fixing with the gate change (not blockers)

### 3. The final tree also lost its branch-SHA check, and the rationale misses this

`design@xtask@checking-contribution-history` says the gates check the contribution tree. It names only intermediate revisions and bad messages as the accepted gap. But `check` never applies `refuse-branch-shas`; only `commits` does.

**Demonstrated** with two disposable commits. The first added a branch SHA to a design file, and its message cited a nonexistent subject. The second was harmless.

| Command | Result |
|---|---|
| `cargo klarch check` | passes |
| `cargo klarch commits` (HEAD alone) | catches the SHA in the tree |
| `cargo klarch commits HEAD~2..HEAD` | catches the SHA and the bad message |

If someone skips the push check, CI passes and main gets a citation that names nothing after the merge. `issue@methodology@a-command-chained-after-a-failing-check-recurs` records sessions pushing past a failed `commits` check, including one over a branch SHA.

**Possible repair:** run `commits` with no range as the local gate. It judges only the tip, so the moving-checker problem does not arise. It passes on this branch now. It would not catch bad messages in earlier commits.

### 4. Rebased commits have no check, and concurrent work makes rebases routine

- The guide says to run `cargo klarch commits` after each commit "while it is still HEAD". After `history move-commits --onto origin/main`, only the last rewritten commit is HEAD.
- With a smoke-test session and the migration both landing on main, one branch will regularly be rebased over the other. If main removes a subject that a message cites, the message becomes invalid. `issue@check@a-record-of-a-deliberation-has-no-form-for-an-entry-another-branch-removed` records this case.
- Previously the range gate caught it. Now nothing tells the contributor to look, and main's history cannot be rewritten afterwards.
- The reason for removing the gate is a changing checker. It does not apply to a branch that leaves the checker alone, such as the planned smoke test.

**Possible repair:** have the guide ask for `cargo klarch commits origin/main..HEAD` after a rebase when the branch does not change the checker's rules.

### 5. Some records still describe the old policy

- `docs/open-issues/which-historical-checks-justify-their-cost.md` ends "This question leaves the present gate in force." That is no longer true here. The consumer question remains open.
- `design@check@every-commit-judged-by-the-tip-checker` still says a stricter branch must reorder or squash its commits, because checker changes are "rare". The new xtask subject rejects this for the one repository that builds the checker. The older subject does not mention the exception.
- `issue@check@whether-stricter-checker-changes-are-rare-in-this-repository` has the same gap, and this branch is strong evidence for it.
- In the plan README, line 314 ("Keep one branch through the four stages") and the "Before integration" duties at lines 293 and 333 conflict with the new checkpoint. The checkpoint defers only the integration duties, and only in general terms. Someone resuming on a fresh branch could follow either.

## What held up

- **Local gate change:** only `commits` is removed. The test pins the gate list, the `origin/main` base and the `check` command. All `xtask` and gates-library tests pass.
- **Consumer gate default:** no gates-library source changed, and its recommended list still includes `commits`.
- **New-project base:** new scaffolds now use local `main` instead of `origin/main`. This is deliberate and in the changelog, and existing projects are unaffected. A stale local `main` could pass locally, but the scaffolded CI creates `main` from `origin/main`.
- **CI:** the workflows still check out the pull request head at full depth, and the required context is still `check`.
- **Preservation:**
  - I found 95 branch hashes cited in added text, and all are listed in `revisions.txt`.
  - No commit message cites a hash from this branch, and no commit is empty.
  - The plan's command for finding its study revision works.
- **Active plan:** the Planning method allows a plan to merge before its work is finished.
- **Current state:** `cargo klarch check` and `cargo klarch commits` pass at HEAD, which contains `origin/main`.

## Knowledge at risk

I found no mention of the 100-commit limit in the project's Markdown documentation. It belongs in Contribute's preparation step and beside `design@knowledge-architect@rebase-merge-alone`. Long migration branches will hit it again, and it is cheapest to learn before the history grows.

## Coverage limits

- I did not run the full suite, Clippy, the documentation build or CI. The session's own notes report 1,932 passing tests before the final commit.
- I sampled the 930-file diff rather than reading it all, and left newcomer experience and tool interactions to the two parallel reviews.
- I read the owner discussion from the reverse-lookup work through Q1334, not the whole transcript. One bulk transcript read was refused, so I used narrower ranges.
- My probe commits were discarded, the checkout is back at `9b9f33115`, and nothing I started is still running.
