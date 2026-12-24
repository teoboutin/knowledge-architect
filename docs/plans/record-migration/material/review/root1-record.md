# Record review of 016848da7: how work reaches main, versions and releases

Reviewed 24 December 2026 in slot 1 at 016848da7, against 9324fa767. I started fresh. The harness had copied one
owner message to the coordinator (Q1505) into my context. It has no bearing on this.

Questions given: (1) knowledge lost, (2) support for each claim, (3) citations that lean on something the new subject
does not say, (4) the four closed issues, (5) finding an answer from titles.

## Verdict

The rewrite is sound in its shape and most of it is well supported. Nearly every quotation I compared holds. Repair
findings 1 to 5 before relying on it. 1 and 2 matter most: one can lose work, the other brings back a misreading that was
corrected once already.

## Findings to repair

### 1. "Nothing to see, go on" is wrong for staged and ignored files (demonstrated)

Where: `git-typed-by-hand`, "Look at what the command would discard", and guide.md, "Look before a command that discards".
Both say to run `git status` and `git diff` on the path before `reset --hard`, `clean`, `rm -f` and others. The design's table
says that seeing nothing means go on.

In a trial repository:

- **Staged work.** `git diff -- f` printed nothing while `f` held staged work. `git reset --hard` then removed it. `git status` shows
  only `M  f`, not the content, so nobody can judge from it whether the work is theirs.
- **Ignored files.** With a file in an ignored directory, both commands printed nothing. `git clean -xdf` deleted it. This is a
  known danger here: `issue@worktree-pool@git-clean-in-the-principal-checkout-deletes-reports`.

The first case is also a lost condition. The lead the owner agreed to on 30 November (df46c259 L1080, L1081) required both
`git diff -- <path>` and `git diff --cached -- <path>`. The commit that opened the issue (153aa8f3a) says the same. The new advice to stage a
file before an experiment makes staged-only work more common.

The old guide also warned about `git reset -- <path>`, which drops staged content that differs from the file. I reproduced
that. The warning is in neither place now.

Possible repair: `git diff HEAD -- <path>` shows staged and unstaged edits together. For `clean`, `git clean -n` with the same flags lists
what would go. Name `git reset -- <path>` again.

### 2. The shortened crates.io policy brings back a corrected misreading

Where: `new-crate-placeholder`, "Publish it once the crate is on main": crates.io "forbids holding a name without
'significant development activity'". Also `retired-crates-remain-on-crates-io`: "crates.io forbids holding a name without
developing it."

The policy, quoted in full in `grounding@knowledge-architect@name-policy`, forbids a package that "exists only to reserve a name for a
prolonged period of time ... without having any genuine functionality, purpose, or significant development activity".
The new text drops "only", "for a prolonged period" and two of the three alternatives.

This misled the project before. eaad212ce (12 November) records as a major finding that the owner had approved a
rule on a too strict reading. The owner then argued from the full sentence that a README stating the purpose is enough, and the present
rule came from that. A reader of the new text could conclude that a placeholder is allowed only while the code is
active, and could not reconstruct why the README matters.

### 3. A constraint on the required check's name is lost, and the tests no longer hold it (demonstrated)

Where: `ci-trigger-shape`, "One job carries the name that GitHub looks for".

- **Lost:** the name also stands in a setting that the owner changes. A pull request that renames or removes the check does not
  report the old name, so the ruleset refuses that very pull request. `one-required-context` said so. Someone splitting or renaming the
  job now has no warning.
- **Tests:** a job is reported under its `name:` when it has one. I made three edits, and all four workflow tests passed on each:
  `name: merge gate` on ci.yml's `check`, `continue-on-error: true` on that job, and a new workflow whose job has `name: check`.
  The first would block every merge. The removed whole-file comparison would have caught the first two (read, not run). It
  never covered the third. The comment on `ci_yml_alone_reports_the_check_a_merge_waits_for` promises more than it checks.

### 4. The owner's words are stretched from "still running" to "red"

Where: `blocking-jobs`, "May I merge while Windows is red or still running?": "Yes. The owner said on 23 December 2026 not to wait for it."

The owner wrote "You can merge without waiting for the platforms job from now on" (c751a0e2 L7014), in answer to a macOS job
that had no machine, on a pull request of documentation only. That covers "still running". It does not mention a known failure. Pull request 177 did merge
with Windows red, with the owner's agreement for that case and because its code was about to be deleted.

Merging while red may be the right policy, since the ruleset allows it. Say that this half is ours. The text also omits that the owner twice asked to wait for
Windows on sensitive branches (4c2ca87f L3338, e9a98dbf L7326). The history report asked whether that still holds. Nobody has answered.

### 5. The paragraph on the other project has a false fact and an unmarked inference

Where: `main-is-guarded-by-a-ruleset`, "Other projects can do without pull requests".

- "it paid for the minutes" is false. thaum 3edff07d says the free quota would be reached and that paid minutes were ruled out.
- "Here the repository is public, which removes the last two reasons" is the investigator's inference. The report says "That inference is
  mine. No text states it." The page presents it as the account.
- The reason it leaves out also applies here: "I don't read the PRs or use them at all." A reader weighing pull requests should see it.

## Citations that lean on something missing

I read the redirected passages and the untouched ones that cite a kept slug. Most hold. These do not.

| Passage | Problem |
| --- | --- |
| docs/grounding/github-actions.md:71 | Says `ci-trigger-shape` reads the requirement as the latest run of a workflow, so an earlier success is no verdict. The new subject never says "latest". Add the sentence there, since someone who reruns a check needs it. |
| crates/knowledge/docs/design/project-knowledge/connections.md:54 | Says the numbering comparison needs the dependency requirement in the Rust scaffold. `versioning-policy` still uses that premise ("New projects pin us exactly") but lost its citation and its `relies-on` to `design@create@rust-scaffold`. A change to the scaffold no longer leads here. This passage uses that very link as its example. |
| a-command-chained-after-a-failing-check-recurs.md:29 | Under "The instructions, as they stand" it quotes the old guide word for word. That sentence is gone. |
| the-merge-predicate-has-no-command.md:14 | Describes reading `headRefOid` and the check's conclusion before the merge. The instructions now use `--match-head-commit` and leave the rest to GitHub. The issue is smaller than it says. |
| docs/plans/engineering-knowledge/first-contact.md:272 | "alongside A and A": the same citation twice after the redirect. The advice to reconsider the broad prohibitions has been carried out. |
| a-changelog-crate-outside-the-citation-free-glob-may-cite.md:38 | Says the subject states that a glob of level `all` matches each changelog. It says only that they are declared free of citations, and adds that `check` reports a citation "wherever it stands". The issue is about a place where it does not. Minor. |
| a-manifest-key-could-declare-a-component-internal-...md:21, 25 | Cites `changelog-entries` for "a change no consumer meets goes to no changelog". That is now only implied. One sentence there would restore it. Minor. |

components.md and naming-and-packaging.md: the redirects do not mislead. Two of them, naming-and-packaging.md:116 and 128, cite
`versioning-policy` for owing an entry. `changelog-entries` (Workflow) is the better target.

## Were the issues rightly closed?

| Issue | Judgement |
| --- | --- |
| the-publish-order-is-spelled-by-hand | Yes. I removed `mutate` from the list, then moved `model` before the crates it needs. The new test failed both times. |
| a-session-cannot-discard-its-own-draft-by-a-restore | Sound to decide, incomplete as carried out. See below. |
| the-workflow-tests-drop-text-that-ci-runs | Partly. The version check it worried about was rewritten. Two of its three reproductions still pass: the escaped job key `"\x63heck"` and the no-break space after `--ci`. Both are far-fetched, and dropping them is reasonable, but nothing says so. The `name:` case in finding 3 is the ordinary form of the same gap. |
| the-root-git-section-restates-its-heads-... | Acceptable, with no reason given. The guide is shorter. Its bullets on SHAs, empty commits and pushing now cite only the area, so a lookup of `rebase-merge-alone` no longer leads to the guide. That is the drift the issue asked about. |

The commit message does not name the four or say what resolved each. The recording method asks for that.

**On discarding a draft.** The substance is the owner's: "'losing' content was actually the point of the command here, no ? An exception could be made
for this case. With a statement that reminds that before using such a command, verify that it won' t lose more than intended" (df46c259 L1074). The
owner has since also rejected the unlimited rule (Q1493). The coordinator told the owner of the decision and invited
correction (c751a0e2 L10281). I would not hold the work for a discussion. Two reservations:

- The owner agreed to an issue "with this lead". Its condition on staged content has to come along (finding 1).
- The owner has not answered yet. The page and the plan should not suggest approval. "The owner found that wrong" is a little stronger than a hedged
  question.

## Smaller losses and imprecision

- **The environment `release` admits only runs of a tag `v*`.** I read the setting and it is still so. The old text said so and gave the command to read it
  again. No maintained page does now. Someone recreating the environment would miss it.
- **Who learns that the weekly run failed?** It is now our only regular macOS run. The old text said that GitHub tells whoever last
  edited the schedule, and that the schedule stops after 60 idle days. Both remain only in the grounding, and the subject does not point to it for this.
- **A pipe does not always hide a failure here.** `rebase-merge-alone` says that after `tail` the shell pushes whatever the check
  found. This repository's Claude Code settings enable `pipefail`, and `false | true` returned 1 in my shell. The advice is still right for other shells and for `;`.
- **"The owner set these classes for the first release."** Agents added refinements, and the row for a looser check was ruled on 12 October, ten days
  after 0.1.0 (0933ff915).
- **"wanted no further guard"** is wider than the source, which says that no tripwire guards an agent approving a deployment (2ada12fdf).
- **Perhaps an eighth placeholder.** On 19 December an agent said that `knowledge-architect-work` "has only its placeholder on crates.io" (codex L61818).
  The issue omits it, and today's report did not query it. I did not ask crates.io. One request settles it.

## Would a contributor find the answer?

Mostly yes. The question titles work, and the tables "What nothing refuses", "Each step can be stopped until the upload" and "In which crate?"
answer at once. Three places are hard to find:

- **"CI failed on something you did not touch"** sits under a title about which systems must pass. A reader with a red Linux check would look in `ci-trigger-shape`.
  The Contribute table does lead there.
- **"May a changelog entry cite the record?"** is answered under what may change after a release. An author opens `changelog-entries`, which neither
  says it nor points there. `check` will tell them later.
- **"Check a commit before you push it"** sits under what GitHub does to commits. The guide covers it, so this matters only to someone looking for the reason.

## What held

- Quotations read in the transcripts and matching: L7014 (runners), 1e82b811 L639, d0585b8d L808 and L947, 03354013 L176, 00eafce0 L75, L90 and L451,
  79378b66 L3892. In commits: 38c53ee6c, 0933ff915, 4dd5f5757, thaum 375e4e55 and 5aac6a0f.
- Numbers against the two reports: 1,033 and 787 runs, 88 pull requests with 6 failures, 31 of 231 macOS jobs, cache sizes, review counts, release times.
- Live settings: the ruleset has no bypass, asks for the strict check `check`, a linear history and rebase alone. The environment needs the owner's approval. The leftover caches
  are still there, as expected until the next push to main. `gh pr merge --match-head-commit` exists in the installed gh 2.107.0.
- `capability-cost-before-migration` is unchanged. `cargo klarch check` reports 170 findings, all missing headings. No citation of a removed subject remains outside plan material.

## Not established

- I did not query crates.io, run the wait command against a pull request, or run the full gates.
- Owner words from before 24 November survive only in commit messages. I compared with those.
- I sampled numbers against the reports and did not recount them from raw data.

The slot is clean and no process of mine is running. The trial repository is deleted.
