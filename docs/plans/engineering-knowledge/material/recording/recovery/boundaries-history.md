# History behind the design, grounding and custom register boundaries

## Main result

I compared Git history with `crates/knowledge/docs/design/project-knowledge/kinds-of-account.md` at 27299c5d8.

| Subject | Does history support it? | What to change |
| --- | --- | --- |
| `design-subjects` | **Strongly.** Measured review data shows what an unclear unit cost. | Its evidence is only the owner's recollection. Cite the measurements, and state when splitting helps. |
| `grounding-subjects` | **Yes, but the project followed a different rule until 21 December.** Two grounding files still state the old one. | Give a test for "reusable". Add a real case where evidence left with its component. |
| `custom-registers` | **Weakly.** One real use is known, in thaum, and the text omits it. The game and numerical-method examples come from no register I could inspect. | Use the thaum case. Explain how readers learn when to consult such a register. |

## 1. Grounding

### Evidence lost its route when its component retired

This is the best case I found for giving evidence its own address.

- 25ec38900 (17 December) retired `agent-skills`. It deleted `claude-code-worktrees.md` and `claude-code-memory.md` from that component's `docs/grounding/`. Four other grounding files moved to `methodology`.
- The worktree file held version-specific measurements with instructions for repeating them. Examples:
  - when a `cd` carries over to later calls
  - what `gitBranch` records after moving into a worktree
  - what `EnterWorktree` blocks
- Other components still relied on it. The same commit changed their checked citations to the phrase "the historical Claude worktree investigation", with no path or revision.
- Three places still say this:
  - `crates/worktree-pool/docs/design/general/feature-worktrees.md:12`
  - `crates/transcript/docs/design/general/the-transcripts.md:159`
  - `crates/transcript/docs/open-issues/list-branch-misses-a-session-that-worked-in-a-worktree.md:69`
- The adoption plan reported that its `reference-loss` criterion "did not fire". That criterion concerned instruction entities. I found no explanation for dropping these two files.

The evidence itself survives:

`git show v0.12.0:crates/agent-skills/docs/grounding/claude-code-worktrees.md`

So this is a lost route, not lost evidence. Some of the content may have been right to retire, such as findings on native skills. The `gitBranch` and branch-prefix findings still support current design.

**What it adds:** the current text says to put evidence "under the component that studies the question". It does not say what happens when that component retires while others still use the finding.

### The routing rule was reversed

1. **11 November, eb21187dc.** Grounding was limited to findings *read* in outside sources. Measurements went to "what it serves". This settled a real confusion: one session had put thaum's agent counts in three places that disagreed.
2. **6 December, 61631efe7.** Measurements of Git moved from grounding into design entries. The history component's grounding file was deleted, having existed only since f14996f00 that same day.
3. **7 December, cf1143cf6.** The file returned, holding only documentation readings.
4. **21 December, 00b2222c7 and 73997a8ff.** Grounding was widened to measurements and internal findings.

**Stale text:** the openings of `crates/git/docs/grounding/git.md` and `crates/history/docs/grounding/git.md` still say measurements belong in design. That contradicts `.knowledge-architect/guide.md:48`.

### Counterexample: embedding measurements often worked

- The shallow-clone table and script remain intact in `design@history@a-shallow-clone-runs-where-the-merge-base-exists`. The other Git measurements I sampled by search term also survive.
- The measurement that `git status` can rewrite the index moved from grounding to design to a test comment in one day (e9be11990). It is still at `crates/testing/tests/history_reword.rs:340`, beside the test that needs it.

This supports the sentence "an observation needed only to understand one choice can stay with that argument". I would not move these measurements wholesale.

A test that fits both cases: **would someone need this finding if the citing design disappeared, or from another component?** This is my inference, not a recorded rule.

### Few citations do not mean little value

I counted exact citations outside plans and changelogs:

- Of 41 grounding subjects, 18 are cited by exactly one design passage and nowhere else.
- Three have no exact citation: `step-shell`, `goal-review-methods` and `workflow-consistency`.
- `step-shell` is in use. `.github/workflows/ci.yml:55` names its file by plain path.
- For the other two I found no use. They are candidates for review, not deletion.

### The 21 December migration

An earlier review, `material/model-recovery/grounding.md` in the engineering-knowledge plan, found that two crates.io subjects had lost their source and five citations pointed to the wrong evidence.

The crates.io source, the GitHub re-check instruction and the goal-standard revision are now restored. The wrong citations appear corrected too. This supports putting shared circumstances in the area opening.

## 2. Design subjects

### What the old unit cost

The rule was one decision per entry. The strongest evidence is in a plan at 28ca67dcc, `docs/plans/milestones/fewer-review-rounds/README.md`, under "The measurement":

- Ten pull requests took 3.4 decision-record rounds on average, against 2.0 for five earlier ones.
- 99 of 129 re-review findings were on text written by the previous repair.
- 27 of 34 splits were of entries the same branch had just written.
- Seven disputes were about whether an entry held one decision, with each side quoting the rule.

**Splitting also created entries of doubtful value.** eebc04e79 lists five that might not deserve a record. The plan says repairers applied splits as the reviewer proposed. Pruning later removed two (418abc00c, 642afe21c). Three remain:

- `a-stale-base-shows-in-the-plan`
- `no-reflog-entry-holds-a-backup-ref-s-commits`
- `clean-needs-no-owner-word`

Their survival proves neither value nor waste. The first now also carries a reflog measurement.

### Evidence in favour of splitting

- 4bf81694d split one entry on Git's file walk into four. Different citing texts needed different parts, and each was redirected to the one it used. That matches the current criterion: keep an explanation together "until readers can use its parts independently".
- An earlier report, `material/recording/early-boundaries.md`, records the opposite failure: bundled decisions surfaced only over several review passes. It warns this could return.

### Check of the other examples

- **The resolver title is supported.** `model-recovery.md:55-66` traces it to an issue readable at 323e7e171 and the repair 7ef893a6d.
- **The owner's remark on splitting** has a partial trace. `partition-by-argument` at 25ec38900 argues that splitting on every implementation choice "obscures which changes require revisiting the same evidence". It does not attribute this to the owner.
- **The installed-skills example** I traced only to 20 December wording, not to an observed reader failure.

## 3. Custom registers

### The real case

- Thaum, the rules-engine project this checker came from, kept readings of an outside rulebook.
- **The need:** b9f9d8e46 (13 August) records that code already treated life totals as visible to every viewer. The rule only requires them to be trackable. The commit calls the reading "probably the right one, and unrecorded".
- **The mechanism:** a9ea4f28a (5 September) introduced declared registers and locations. Part of its reasoning was that a tracker outside every component "had no anchor", so nothing could cite it.
- **It had its own gap:** 28d0dbb30 notes that the decision to make interpretations a register "has no design home".

This is a *file* register with fixed sections and a status field. The check README still documents it (from line 246). The current subject mentions file registers in one table cell and gives no example.

### A capability that went with the old search

- `search-whole-for` had a whole register read when work touched named components. Thaum's readings mattered to engine work even where nothing cited them (v0.12.0, `crates/model/docs/design/registers.md`, `registers-are-declared`).
- 5f883f650 retired it with the old search. The migration note tells projects to put such conditions in their investigation method.
- An earlier report, `early-homes.md`, found no reason for the removal. The changelog does give this replacement, but I found no argument that it works as well.
- `custom-registers` says how to name and place a collection. It does not say how someone learns they must consult it.

### The other examples

- **Game design:** a7f7f1b39 calls this "the motivating case". It led to directory registers, which 375d4e459 retired in favour of areas. The need for a separate collection survived; the need for an anchor per topic did not. I found no record of real use.
- **Numerical methods:** I found this only as an illustration in the plan.
- **This repository** has never declared a custom register in its root manifest. Only test projects do.

### A project collection that was right to be temporary

`docs/retrospective-reports/` held analyses of received reports. Each left once its outcomes were carried out (for example a8ed65cfe, 1c59b37d8), and the README said how to find them in Git.

It had its own audience and format, but its lasting results belonged in issues and design. One limit: 008f738e3 had to repair an issue that named an analysis by a bare filename that was due to disappear.

So **a distinct audience or format is not enough**. The collection must also stay useful on its own terms.

## Suggested changes, in priority order

1. Restore a usable route to the Claude worktree evidence. Bring back the parts still relied on, marked as Claude Code 2.1.337, or cite the v0.12.0 path.
2. Correct the two Git grounding openings.
3. In `grounding-subjects`, add the retired-component case and the reuse test, and keep the exception for embedded measurements.
4. In `design-subjects`, cite the review measurements and the file-walk split as opposing cases.
5. In `custom-registers`, lead with the interpretations case. Say that a project must tell readers when to consult the register, and that temporary collections need none.

## Limits

- I followed selected trails through 3,304 commits. Claims that something is absent rest on text searches.
- I did not read the owner conversation. Owner views come from commits and plans.
- Thaum's own register is not in this repository, so I could not see its entries or whether readers used them.
- The review figures are the project's own counts. I did not retake them, and the two groups of pull requests may differ in other ways.
- I did not rerun the Git or Claude Code measurements, or test whether the Claude findings hold for current versions.
- My citation counts miss plain paths and paraphrases, as `step-shell` shows.

I made no project edits, and nothing is still running.
