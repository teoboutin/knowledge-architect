# Review of the rewritten record of the Git tools, at 0bd6dbe0f

Read in slot 1. I read the new design and grounding, the old text in the parent, the four reports,
the citing passages outside `crates/version-control`, and the pool and replay code. I built `klarch`,
tried it in a trial repository, and ran both fact scripts with Git 2.53.0 and 2.43.0. I checked about
20 quotations against the transcripts. The owner's global instructions and the project's AGENTS.md were
in my context, and a one-line note of unknown author about the coordinator session. No design discussion was.

**Conclusion.** The new text is sound in the main. The titles work, the quotations are mostly exact and
nearly every statement I tried against the code holds. Repair findings 1 to 8 before relying on it.
The rest is small.

"Defect" means shown by the evidence named. "Judgement" is my reading.

## Main findings

### 1. The owner's memory argument for keeping slots is lost, and the heading suggests the opposite (defect, Q1 and Q2)

`design@worktree-pool@slot-persistence` has the heading "Reuse does not solve memory". On 22 December the owner
said "building a project takes cpu time, but it also takes vast amount of ram, and that is a resource
harder to acquire", then "these arguments should be recorded here" (codex 01a27ad6, L101185 and L101197; also
in pool-history.md section 1). The old subject opened with it: memory pressure is "a reason for keeping
slots even where waiting for builds would be acceptable".

A maintainer who finds builds fast enough could now drop persistence, thinking only time is at stake. The table
is right that first builds still coincide. It needs the other half: reuse avoids most of the large builds.

### 2. "Ten new slots did not fit in memory" is wrong (defect, Q2)

Same subject, row of 7 December, with "The pool existed by then". The retrospective says the take *failed* there,
and "the session added ten worktrees by hand under its scratch directory"
(pending/2026-12-07-knowledge-architect-planning-split-klarch-workflow.md, W2). pool-history.md contradicts itself:
section 1 says slots, section 4 says made by hand.

`design@version-control@git-floor` has the matching error. "Every take of a pool slot would have failed there
too" should say that a take did fail, which is stronger evidence for the floor.

### 3. A root design still promises that old pools are found (defect, Q3)

docs/design/tools-and-workflow/what-the-tools-and-the-workflow-hold-to-together.md, about line 14: "Existing
worktrees under the common Git directory remain discoverable under `design@worktree-pool@pool-location`."
That subject now has a section titled "A pool made by an older version is not read", and `Pool::slots` accepts only
`<pool>/slots`. The citation kept its name, so no redirect touched it.

### 4. `a-path-is-bytes` now states the rule that a deleted issue warned about (defect, Q2 and Q4)

New text: "So a path is written with `/` when it goes to Git as text." The old subject excepted a pathspec given as an
argument. The code still does that: `git_tracks` in crates/knowledge/check/src/commands/mod.rs passes the path as
the system spells it, and `refuse_ignored` in crates/create/src/command.rs uses `rel.display()`.

The deleted issue `the-head-on-paths-named-with-slashes-...` said that readers would apply the rule to pathspecs, and that
"Git for Windows normalises `\`" had no source. The rewrite removed the exception and the unsourced premise
together. The question is still open: is the native spelling safe there? Restore the exception and say that
it is unverified, or keep the issue.

### 5. The rebase procedure in the guide cites a subject that says nothing about rebasing (defect, Q3)

.knowledge-architect/guide.md line 264, on `move-commits --onto origin/main`, now cites
`design@history@a-gather-sits-at-its-anchor`. That covers `squash-scattered` only. The material is in
`design@history@when-a-rewrite-stops` and `design@history@changing-past-commits`.

### 6. Root designs cite `git-tools-stand-alone` for a prohibition it disclaims (defect, Q3)

The subject says "Nobody weighed this as a lasting rule. If the pool one day needs something from a project's manifest,
look at the need first." These passages take a firm rule from it:

- docs/design/components.md, about 347: "a dependency the pool must not have, per ...". It carries the argument for
  the crate boundary.
- docs/design/components.md, about 636: the crates "may depend on nothing of the checks, per ...", under a title that says "may not".
  The same citation now stands twice in that sentence.
- docs/open-issues/component-heads-may-argue-a-criterion-by-a-second-reason-to-change.md, about 32: "argues for the pool: that a
  crate must not take the dependencies of `check`".

The new wording is supported by the evidence. The three users need to be weakened, or listed for the root part.

### 7. Failed creation against released slot: two pages point to an explanation that is gone (defect, Q1 and Q3)

A failing `post-checkout` hook can leave a registered worktree holding work of the hook. The take removes it only if
nothing in it is hidden and HEAD is where it was asked to be, because no release gave it up. The old `take-resets-slot` said so. The new one
does not. Both of these send readers there for it:

- crates/knowledge/methodology/docs/design/project-knowledge/discovering-valuable-knowledge.md:57, "for the distinction between a
  failed creation and a released slot"
- organizing-explanations-for-readers.md:46 in the same directory, "for the resulting distinction"

`rollback_worktree` still behaves this way. Someone could simplify it to a forced removal, as for a slot. The Git fact behind it is label
F14 in git-facts.sh, and no grounding subject mentions it.

### 8. A bulk replacement falsified quotations (defect, Q2)

`index --staged` became `generate --staged` inside quoted and historical text in two issues of `check`.

- an-extension-s-generated-file-...: the quoted commit title. The real one is 3c3752ca3, "A missing or out-of-date
  generated index names `index --staged` under `check --staged`". A search for the title as now written finds nothing.
- index-staged-leaves-...: a quoted sentence of the primer, and what a session ran in thaum on 0.9.0, before the command
  had that name.

Both also mix `index` and `generate --staged` for one command, for example "names `index` or `generate --staged`".

## Smaller findings

### Lost, and likely to be needed (Q1)

| What | Where it was | Why it matters |
| --- | --- | --- |
| After a refused rebase, a hand rebase can merge a generated index without stopping. All 41 commits then failed. | rewriting-history.md sections 4 and 9 | `when-a-rewrite-stops` advises "Rebase by hand" with no warning to regenerate and run `commits`. |
| A commit the generator cannot read stops a whole rebase, even if the next commit repairs it. | rewriting-today.md section 1 | It is missing from the table of what stops a rewrite. The text on folds suggests that such cases now pass. |
| A commit that was empty from the start is kept. Only one the rewrite empties is refused. I tried it with `--onto`. | Old `a-rewrite-refuses-a-commit-it-empties` | The new row reads as covering both. docs/plans/engineering-knowledge/planning.md:372 sends readers there for this distinction. A code comment still has it. |
| Two projects in one repository share the slots, and each take deletes the other's `target/`. Submodules are not filled in. A bare clone has no pool. | pool-today.md sections 1 and 8 | No subject or README says it. An issue or a short "what the pool does not serve" would do. |
| Preparation depends on the task and only the dispatcher knows which. Agents may start as soon as their own slot is ready (Q316, Q317). | codex L41234 to L41243 | The text says to build all slots, then start the agents. It keeps Q318 and drops the other two answers. |
| A rewrite takes about 0.55 s per commit here with generated files, 11 s for 20 commits, printing nothing meanwhile. | rewriting-today.md section 1 | Someone will take it for a hang. |
| The scripts for `log.showSignature` and `--topo-order`. | Old `git-output-read-...` | Both findings remain, with no way to repeat them. |

Dropping the kinds, the job count, the coexistence with 0.12, the format version, the JSON rivals and the module
layout loses nothing I could connect to a need.

### Claims and sources (Q2)

- **Use counts look exact and are not.** `changing-past-commits` gives 179, 30 and 19 as counted. The source calls them
  approximate. The other investigator found 118, 16 and 11, as minimums and without Codex. Say "about".
- **The owner's hedge is gone.** `scratch-per-agent-of-a-take`: the owner "asked to" put scratch beside the worktree. The original is
  "maybe make it simpler by ... But then it might not have automatic cleanup. At least it makes finding it later easier"
  (5cd482cf L204). The cost they named is the one `prune` now has.
- **The owner named a principle.** `one-tested-way-to-use-git` uses codex L69463, where the answer includes "making sure
  future work follows it goes through declaring a principle". None is declared, and nothing says that this was left out.
  The owner was also describing how the subject should read, not asking for the library at that moment.
- **A pointer misses its target.** `generated-files-regenerated-through-a-hook` cites `design@check@one-list-of-generated-files` for the handbook
  exception. The explanation is in `design@check@check-publishes-the-generated-files-of-a-commit`, under "A replay leaves
  the handbook as the commits had it". The old text had the same error.
- `range-and-base` gives a shallow clone as the only cause of a missing merge base. Two code comments and a test cite it
  for "naming both causes", the other being unrelated histories. The program names both.

### Citations whose conclusion moved (Q3)

- crates/gates/docs/design/general.md:460: "as that head argues a tool relying on the ask does". `build-output-is-ignored`
  no longer argues that.
- docs/design/reaching-main.md:400 sends readers to `take-resets-slot` for why reuse beats skipping or recreating "and at what cost".
  Skipping is in `release-relinquishes-the-slot`, recreating in `slot-persistence`.
- organizing-explanations-for-readers.md:204 describes `release-relinquishes-the-slot` as comparing with a fresh checkout and
  pointing to `slot-persistence`. It did on origin/main. The first stage removed that.
- crates/knowledge/check/docs/open-issues/no-head-argues-that-the-checker-runs-from-a-pre-commit-hook.md quotes `index-file-variable-kept`:
  "leaves a pre-commit hook unable to run the checker at all". The sentence is gone.
- crates/knowledge/model/docs/open-issues/the-walk-does-not-report-what-the-per-clone-exclude-file-removes.md gives the floor as 2.38. It is 2.43.
- what-the-tools-...:12 cites `a-path-is-bytes` for how `git` spells the paths it *prints*. The subject no longer covers that.
- `grounding@git@rebase-interruption` says that it grounds `replay-and-fold-...`, on an argument that subject dropped. Nothing cites it now.
- Repeated citations left by the script: components.md:340, 341 and 636, what-the-tools-...:304 and 305, and the head of history/src/replay.rs.

### Stale text beside the code

- worktree-pool/src/prune.rs: the documentation of `prune` still says that it removes Git's records and can fail in
  `git worktree prune`. No code calls that now.
- worktree-pool/Cargo.toml: the published description still promises "a build job count".
- git/src/refs.rs: the edit left a blank line in the middle of the module comment.

## The deleted issues (Q4)

| Issue | Settled? |
| --- | --- |
| history-rs-is-past-one-read | Yes. 49 KB now, from 77. The largest sources are take.rs and rewrite.rs, about 55 KB each, which I estimate at 21,000 tokens against the 25,000 limit. |
| the-git-library-s-failure-contracts-on-one-branch | Yes, it only grouped three issues that remain. The roadmap lost its line for them. |
| the-head-on-paths-... | **No.** See finding 4. |
| the-report-of-dropped-signatures-... | Yes. The reason is given. |
| whom-the-git-library-serves-... | Yes, with the owner's words. What remains is in `tools-run-git-past-the-wrapper`. |
| three-cases-of-the-merge-replay-have-no-test | **One of three.** history_replay.rs now covers a move that changes the files at HEAD. I found no test that swaps two commits with one subject, nor one that reads the plan lines of `move-commits` or `squash-scattered`. rewriting-today.md called both accurate. Agents act on those lines. Keep the issue, or say why the tests are not worth having. |
| pruning-worktree-records-... | Yes. Nothing calls `git worktree prune`, and `worktree add --force` touches one path. |
| the-job-count-divides-... | Yes. The count is gone. |

## Finding answers by title (Q5)

I listed the registers with `klarch show` and picked a subject from titles and headings alone.

| Question | Result |
| --- | --- |
| Why not simply run `git rebase`? | Found at once |
| My rewrite was refused, what now? | Found at once |
| Can I delete this slot? Who may release it? | Found at once |
| Why is `target/` required to be ignored? | Found, if one looks in the pool. The open root issue covers the rest. |
| Where does the branch of a new feature worktree start? | Found by heading |
| How do I rebase onto main with these tools? | Partly. No title or heading names `--onto` or a rebase onto main. |
| What does the pool not support? | Not found |
| What happens to notes on rewritten commits? | Not in the design. One clause in the CLI README. |
| Why does a take warn on stderr, and who uses `--json`? | Not found. The CLI README states the behaviour. I would leave it. |

Titles written as questions work well here.

## What withstood the challenge

- `klarch check` reports 207 findings, all missing headings, none under `crates/version-control`.
- Both scripts agree with the grounding on both versions, including the differences it names.
- `move-commits --onto <new> --base <old commit>` moves a stacked branch without bringing the old commits back.
- `--base` above a merge gets past the refusal.
- A take asks about `target/` once, refuses a commit that tracks it before touching a slot, clears a rebase, a pick
  series and a bisect, and cleans last.
- Only `invocation.rs` starts a process in the Git library, and only `last_changed` and `rev_parse` hide a failure.
- Every other quotation I looked up matches its source, apart from those named above.

## Not covered

- Windows, `git-facts.sh`, `automatic-gc.sh`, and Git 2.40.
- The test suite. Statements on tests come from reading and searching.
- Citations from docs/plans, except where the commit changed them.
- The subjects of the first stage, except where text around them changed.
- Quotations known only from commit messages, such as the wish for `check --staged` in a hook (9be9bdb00, reported by an
  agent). `index-file-variable-kept` states it as the owner's without that limit.

I deleted my trial repositories. The script outputs and quotes.txt are beside this report. The slot has no
changes, and no process of mine is running.
