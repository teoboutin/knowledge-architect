# How work reaches main and how releases are published: the history

Checkout read: dcabc64d0 (pool slot 1). Written 24 December 2026.

**Questions given.** How did this repository come to bring work to main and publish releases the way it does? What went
wrong, what did the owner ask for, what was tried and dropped, and which reasons have real support?

**How to read a source.** `c751a0e2 L7014` is a session and a line: `cargo klarch transcript show --all-projects
--conversation --from-line 7014 --to-line 7014 c751a0e2`. `codex` is codex:01a27ad6-b575-76d1-a4c6-9d7154ca0a42.
`prompt c:353` is line 353 of `~/.claude/history.jsonl`. "In commit X" means an agent quoted the owner in that message.
I could not check those quotations against a transcript.

**Coverage.** Claude transcripts on this machine start on 24 November 2026. The prompt history goes back to 21 October,
with the owner's prompts and no answers of the agent. Everything before that (the ruleset, trusted publishing, the first
version policy) survives only in commit messages and in one plan. I read the full owner text of every session that matched the subject,
and the exchange around the consequential ones. I did not read every agent message of the Codex session.

## 1. Short answer

- The main shape is the owner's: pull request only, linear history, green check, publish from main after the tag, one version
  for all crates, class table for the version, one changelog per crate, Linux alone blocking, weekly cache run, macOS off
  pull requests. Most were proposed by the owner or argued by them, not approved in a batch.
- Real incidents support: the clean-tree rule, "no commit without a file", the message of a stopped rebase, the run lookup,
  no pull request before the work is ready, changelog entries written on the branch and reviewed at the release, and the
  placeholder order.
- Four things in the record are now contradicted by facts. See section 2.
- Nobody weighed, as far as I could find: "up to date with main" as a separate cost, the partial-publish loop against use, weekly
  against another interval, and whether every release needs all its hand checks.

## 2. What the current record gets wrong today

1. **Caches of closed pull requests are not cleaned up.** `cache-cleanup.yml` ran 29 times, always with success. On 24 December
   the repository still held 33 caches, 6.5 GB, and 24 of them belong to pull requests that are closed. Examples:
   PR 164 closed on 18 December at 09:52:43, its Windows and macOS caches were saved at 09:58 and 10:02. PR 171 closed at 23:58:38,
   caches at 00:03 and 00:08. The cleanup runs when the pull request closes, and the jobs that block no merge finish later and
   save after it. The agent saw this once on 14 December and judged it rare (79378b66 L4530): "This can happen again only for a pull
   request whose platforms jobs finish after it closes and whose key differs from main's." Both are common, since the merge does not wait
   for those jobs and main's key goes stale at any change of `Cargo.lock` until the weekly run. The owner's wish was: "I want things to run
   smoothly on their own, so things that are stored and can no longer be useful might need to be deleted explicitely" (79378b66 L3892). Eviction
   after 7 days and at 10 GB still bounds the harm. A run started by hand on a branch also leaves three caches nobody deletes
   (`platforms-without-macos`).
   Check: `gh api 'repos/teoboutin/knowledge-architect/actions/caches?per_page=100'` against each pull request's `closed_at`.
2. **"A crate on main is published by the next release" did not hold.** `placeholder-at-the-merge-of-its-crate` says the placeholder's README
   "holds by construction". Between 17 and 23 December crates were added and removed with no release between: work, agents,
   claude, codex, orchestration, execution, journal, local-state. An agent reported that `work` "has only its placeholder on
   crates.io" (codex L61818) and that `execution` and `local-state` have one (c751a0e2 L3970). The owner was told that deleting them is
   theirs (c751a0e2 L4069, L4291). I found no answer, and I did not query crates.io, so the exact set and its state are open.
3. **"Every project that uses a crate pins the checker" no longer stands.** The owner agreed to it on 1 December (section 6). On
   17 December they named uses without the checker (codex L27742): "mutate: here we have a really interesting tool that no one else provides afaik, and
   completely standalone" and "history crate: a useful tool. Personally I have a klarch installed on most of my machines by cargo at user
   scope, and I'd probably use it in projects not using the workflow." The current text of `version-lockstep` already dropped the premise. What it
   now argues instead (a compatibility mapping) is an agent's argument, which the owner accepted with "nothing to contest" (03354013 L386).
4. **The tag push.** The subject spends most of its length on one refusal by the harness on 12 November. Since then the owner asked the session to tag and
   push at both later releases and it worked (fcf62d6f L2877, 79378b66 L1696 and L1728). So: one refusal, two pushes that worked when the owner asked.

## 3. Reaching main

### Where it came from

- In thaum, 13 August: all work on a branch, a draft pull request, a squash to one commit, a fast-forward. The same day the owner committed "no more squashes"
  (thaum e8fa8967) and "remove merging a branch. CI down on my account, and too much procedure" (thaum 5cc3f18a). No reason is
  given for the squash decision beyond those titles.
- 1 October: this repository copied that Git section (plan `docs/plans/v0-1-extraction.md`, section 4.6, at fdde69bec^). The history was pushed
  straight to main once, as the only exception.
- 2 October: the ruleset. The owner, quoted in 38c53ee6c: "since our workflow requires a PR with passing CI, we might as well configure the repo to only
  allow merge via PR and green checks (and enforce linear history there)", "a ruleset on main can forbid direct pushes (I am certain
  of that). Then, our merge workflow would use the gh API instead of a local merge and push", and "This is much cleaner than a "rebase and merge" button, which
  makes CI meaningless if history was not already linear." No incident is named. It replaced a convention with enforcement.
- 7 October: **thaum went the other way** (thaum 3edff07d). CI took over 10 minutes there against under 2 locally, sessions waited, the minute quota
  would run out, and a private repository on the free plan cannot enforce the check. The owner: "agreed. I don't read the PRs or use them
  at all." This repository keeps pull requests because it is public, with free runners and an enforced ruleset. That inference is
  mine. No text states it.
- 21 December: the shipped default for adopters is a local merge, on the owner's reasons (codex L76153): "local merge is the default because 1. in a new
  project there would often be a single contributor. 2. setting up CI from the start is bothersome." With a limit (codex L76338): "yes the default
  procedure should warn that it is only safe under a single shared checkout, no concurrent development from other principal checkouts, whether on
  same machine or on a different one".

Since 15 October: 186 pull requests, 184 merged.

### Merge method

- **The owner wanted a fast-forward**, and still does. They believed GitHub keeps the commits when history is already linear (38c53ee6c). A probe repository
  showed new SHAs with the same trees (0a60241b1). On 21 December (codex L98912): "can you investigate whether gh still does not support any
  sort of pure fast forward merge ? gitlab does afaik, this is really inconvenient". Answer: still none (codex L98939).
- The agent first argued that main must receive the same SHA that CI tested. The owner rejected that (38c53ee6c): "IMO, you are taking "the commit CI tested is
  the commit main receives" far too litterally". Do not bring this argument back.
- **Cost met: 100 commits.** GitHub refuses a rebase merge of more. The branch of 21 December had 249. The owner chose to group them into one pull
  request and keep 96 landmark trees (codex L98789 to L98854). It became 99 commits.
- **Cost met: a commit without a file vanishes.** A pull request of eight commits gave main six; the two others held rulings of the owner (a5cf14509,
  4 October). The owner later applied it themselves (1e82b811 L1325): "An empty commit won't be kept by the merge, so amend an existing one".

### Up to date with main

The strict check comes from the owner's point that CI must judge a linear history. It forced a rebase and a new run at least three times: 71f693d5 L1457 ("another
branch is being merged, we'll need to rebase and repass ci"), b6878ddf L7349 ("You've been unlucky, your PR ended up submitted at nearly the same time as another one..."),
5745f51d L319. With a 4 minute check the cost is small. I found no case where it caught a broken combination. Nobody weighed this
cost separately.

### No SHA of the own branch

It follows from the rebase merge. The check is the owner's idea (0a60241b1): "maybe we could add a check in the gates that looks for references to commit sha's of the
current branch (in tree and commit messages), and fails if that happens". One citation had already gone stale before it (41c2fdcfc: a tripwire cited "a SHA
main never received"). On 14 December the owner widened it to compare with the base (613e6f6b L15), because a check of the last commit alone let a citation
be pushed. I did not count needless stops.

### Checks before a push

- In thaum, two review records passed the check after the commit and failed the merge gate after the push. The owner ruled the check unconditional (thaum b69738dc,
  4 October). Here it came the same day from a retrospective finding, approved among six (2e26f1c27).
- "In a command of its own" has two later slips, both pushes chained on filtered output (pending retrospectives 2026-12-07 structured-findings P2, 2026-12-13
  record-gate). In both, nothing wrong was pushed or it was repaired at once.
- 21 December: the owner dropped the full-range `commits` gate for this repository (codex L75076): "TBH this is a check that makes little sense to enforce overall, especially onto
  ourselves, where it is often more problematic than truly useful." and "this gate has the defect that it does not show the same behavior once on main than on the
  brannch". **They kept it for adopters**: "On a target project it makes more sense because this gate passes for every commit on main between to version bumps". Q1332 to Q1334 (codex L98311) settle it: "q1332 I favor yes / q1333 yes I favour this /
  q1334 agreed." The case was 220 of 246 old commits failing today's rules.

### Clean tree and no lost content

The report `docs/plans/record-migration/material/version-control/loss-history.md` covers this. Three additions.

- **Best source: a commit by the owner alone**, thaum 5aac6a0f, 30 August: "Running `checkout -- <path>` with uncommitted changes to revert a mutation
  has already happened several times here. You can stage the file before applying the mutation, for example."
- The rule was first much stricter, "While work is in progress a branch is append-only". **The owner narrowed it** on 20 August (thaum 375e4e55): it "protected against one
  hazard — an agent editing past commits with in-progress changes in the tree, and losing them — and forbade more than that hazard covers". A copy that reads as a
  general ban goes back on that ruling.
- `git rm -f` lost content twice (589cb7291, 7 November). It also stopped harmless acts twice, and the owner proposed an exception for a session's own
  draft on 30 November (153aa8f3a). That is still an open issue.

### Pull requests, drafts and CI triggers

| When | Shape | What happened |
| --- | --- | --- |
| Aug to 2 Dec | Draft at the first push, CI skipped on drafts | 787 of 1033 runs of `ci.yml` were skipped. GitHub reports a skipped job as success, so watches ended on it |
| 27 Sep (thaum 012bd4cb) and 6 Nov (589cb7291) | Same | Marking ready right after a push ran CI on the old head, or a skipped draft run cancelled the real one |
| Since 2 Dec | No pull request until the work is ready, CI on each push | None skipped since |

The owner (1e82b811 L639): "I see little value in CI running over such intermediate states, it would just be more stuff for agents to watch at all times." and (d0585b8d#2 L808): "The
thing that bothers me is that on every PR and session, agents fail watching the in progress run, because their watch command catches the previous run,
which was skipped and reports a pass afaik (or something that looks like a pass)." and "I don't have much of a need for the draft PR, I never look at them."

The owner's own shape (run when marked ready, then by hand) was dropped on a fact of GitHub: a run started by hand satisfies no required check. They agreed (L947): "Agreed on shape N+M+ the
other items, it does seem like it solves all problems."

After the change the median time from opening to merge fell from 121 minutes to 7. That mostly measures the later opening, not a faster process.

### Which systems block

1. 25 November, the owner asks for Windows and macOS jobs: "I lean to having the parallel CI jobs on other platforms be blocking." Purpose (1e82b811 L209): "The goal
   being that a consumer project can keep building on windows (to deliver its product, not for development purposes) even when depending on knowledge-architect". **macOS had no reason of its own**: "While we're at it, we might as well do the same task for a port to macos" (L4).
2. 2 December, reversed by the owner after one week (d0585b8d#2 L808): "It is slowing down merges a little bit. TBH these checks are not truly needed on every merge actually. They only really matter at release time."
   Their premise (L947): "the only target project using main is knowledge-architect itself, and development of knowledge-architect happens only on linux systems, which I can guarantee as the owner and only contributor as
   of now." The requirement of the gates at a release was their question in the same message. On 17 December they gave the link again (codex L27754): "this requirement was introduced to justify that the main branch would be allowed to
   fail the platforms ci, while a release would enforce it."
3. 5 December, an exception by the owner (4c2ca87f L3338): "for merging this branch, wait for the windows gate to pass, don't press merge before it completes. The branch touches several things that could be sensitive to
   platform I believe". The next day again (e9a98dbf L7326). **No current text carries this use of judgement.** On 23 December (c751a0e2 L7014): "You can merge without waiting for the platforms job from now on." I read that as replacing it. Ask if it matters.
4. 24 December, macOS leaves pull requests. The owner (same line): "Tbh I'm more and more considering removing the macos job there, GitHub never has any runner free for these recently, and amcos never had any failure linux did not afaik. This would
   simplify things". The last part was wrong, they were told so, and answered "1499 yes" (L7617).

My own count over all attempts of `ci.yml` and `platforms.yml` since 25 November:

| | Jobs | Failed | Never got a machine |
| --- | ---: | ---: | ---: |
| macOS | 168 | 3 | 36 cancelled with no runner, 23 of them after about 15 minutes |
| Windows | 169 | 9 | 0 |

- The commit da1777de8 counts 31 of 231 over a wider window and all workflows. The two agree in kind.
- One of the three macOS failures was no defect: the job started after the merge and failed the up-to-date gate (46930090416). Repaired in PR 98. The owner said it could only be found by use (16ef76ea#2 L4280).
- The Windows failures I opened are all failing tests. One was a product defect: the home path leaked through `--redact` (run 46517048652).
- The Linux check failed 3 times in 207 completed runs, not counting runs with three systems. So the local gates catch nearly everything.
- First-run time of the required check before and after the weekly cache: median 5.6 and 5.4 minutes. **The cache shows no useful gain on the job people wait for.** Test growth may hide some.

### Waiting for a run

- `gh run list --commit` returned nothing for 12 minutes, then for over 25, while the run existed or had passed (PR 97, d0585b8d#2 L4200 and L4265). The pull request's `statusCheckRollup` showed it within seconds. Strong evidence.
- Even so the owner had to report a failed Windows run on 23 December (c751a0e2 L2790): "I suspect your pr watch tool is flawed though..." The agent agreed that no event had reached it.
- `gh pr edit` failed in gh 2.46 without changing anything, in 4 sessions. The owner asked for it to go in the Git instructions; the agent found the cause and advised a newer gh instead (7de05d4d L394 to L431).
- A lead, not tried: the gh installed here prints a hint about `gh event listen`, which waits for a pull request event.

### When to merge without asking

- The owner, 6 December (0940a6c3 L640): "I would like to add a small addition to this project's claude.md about branch workflow: a standing instruction to proceed to review and merge when nothing waits on my words anymore." When the agent began
  to search the record: **"no design, no record. This is an instruction from me, standing in the project, in root CLAUDE.md. there is no need for any of that"** (L693). So write no design subject for it.
- The owner gave ventus a similar instruction on 4 December, because "previous sessions here were not pushing by themselves after merging" (a21587fd L1143).

### Plan documents

11 December (952429fc L5): "plan documents (spec or milestone) always get merged before the work, on their own" and "the plan review **is** the review before the merge". Reason: sessions did it three ways and one cost "a fairly large review for little value". This belongs to the
plan method now. I did not check whether it survived the rewrite of December.

## 4. Caches

- The weekly run is the owner's design against the agent's default of a run on each push (79378b66 L2255): "Is rebuilding a cache on every push worth that much ? I'd consider a cache.yml that runs maybe weekly on main. That would maintain the 7 days cache." The seven days are GitHub's eviction delay.
- Problem: a cache saved by one pull request cannot serve another, so each first run was cold. The storage stood at 10.6 GB.
- `save-if` was dropped because a pull request's cache does serve its own later pushes (L3845). The owner had asked about it.
- Parked by the owner as a todo (L2416): a `--cache` flag of the gates, for private projects that pay for minutes: "I'd defer it in a todo rather than drop in full."
- The measured gain was "lost in the noise of single samples" (L2524). The owner chose the run without a figure.
- See section 2 for the leftover caches.

## 5. Publishing

### From main, after the merge

The owner, 2 October (da5267ae0): "Shouldn't publish to cargo happen after on main, after the tag has been set ?" and (83b2cdb2f): "pushing to main *can* be undone, while publishing on cargo can't really be." 83b2cdb2f says the longer
arguments in that commit "are the agent's, which the owner agreed with". An earlier worry of theirs was that every merge would become a release (plan 0.1, section 3.2).

The owner decides when (00eafce0 L451): "a release happens only on my initiative and approval anyway. There is no need to worry too much about this. I won't push for a release in the middle of a milestone."

### Credentials, approval, tag

From 44cb3fec0 (15 October), agent's account:

| Choice | What is supported |
| --- | --- |
| Trusted Publishing | The owner asked about a token in a repository secret, and chose this "on learning that it exists". No incident |
| Approval of the `release` environment | Approved. It was stated then that it is no barrier against an agent whose `gh` holds the owner's token. The owner ruled that no tripwire guards that (2ada12fdf) |
| Trigger by tag | Approved "as "I think" good". The owner saw no real reason for the tag to wait for the publish |
| Loop that skips a published version | Approved. **Never used**: the release workflow ran six times (0.7.0 to 0.12.0), each a success at its first attempt |

The first six versions were published by hand. I found no yanked version mentioned and no failed or partial publish in any session or report.

The real partial-publish risk was a new crate whose trusted publisher is missing. The owner confirmed them each time (fcf62d6f L2877, 79378b66 L1732).

At 0.12.0 macOS waited for a machine. The tag was pushed at 12:15 and the three systems had passed by 12:43. The owner asked meanwhile: "If no runner picks it up, is that going to prevent release ?" (79378b66 L1760).

### Placeholders

- Problem, measured on 12 November (75e41f61d): with "require trusted publishing" on the old crates, a new crate that pins one cannot be published by hand before the tag, since cargo finds no such version. Eight new crates were due at 0.10.0.
- The agent's default was the other shape, also "the owner's first lean". The owner then chose the placeholder because it is the same step for each later crate.
- The first timing rule rested on a misreading of the crates.io policy, shown to the owner as a requirement. Their correction led to the present rule (eaad212ce). The moment, the merge, was the agent's and the owner agreed.
- In practice the owner has them prepared ahead, in `~/dev/klarch-placeholders` with a script: "can you prepare the placeholder in ~/dev/klarch-placeholders in advance though ?" (7a1532b1 L3696). Five of the six asked for on 17 December (codex L27091) were for crates later removed.

### What release reviews found

| Release | Found before publishing | Source |
| --- | --- | --- |
| 0.8.0 | One false entry, missed by two reviewers, found by the session testing it | retrospective, P1 |
| 0.9.0 | Two stale hand-written lists in the release steps | P1, P2 |
| 0.10.0 | 8 findings: 3 missing entries, 4 about intermediate changes, 1 misplaced | P2 |
| 0.12.0 | 9 entries repaired in one crate, 6 of them false at the release | 79378b66 L1535 |

So writing entries on the branch does not make them right, and the review at the release earns its place. One reader for a range of 452 commits left gaps at 0.10.0.

## 6. Versions

### One version for every crate

- Plan 0.1, section 3.1: "the owner called it "critical"", for the crates and the skill text. No fuller quotation survives. The reason recorded then: a project never runs a checker whose skills describe another version.
- The owner deferred the question on 12 November and on 26 November asked that it be discussed before the next release (00eafce0 L269).
- 1 December, the owner (03354013 L176): "There does not seem to be a strong signal to change our process as you remark, so we can keep the current situation. More than serving consumer, my worry tbh was about flooding crates.io. If everyone were to publish
  new versions with no change regularly, they would face major issues. It's more of a good practice thing." and "In the longer term, crates will start to stabilize, and I expect less changes to happen."
- So: kept for lack of a reason to change, with a cost the owner cares about. Not a ranking of lockstep over the rivals. The three rivals, per crate, only two leaves, and skipping unchanged crates, are the agent's.
- The step that lists unchanged crates at a release was agreed (L369). At 0.11.0 that was `mutate`, at 0.12.0 `history` and `worktree-pool`, both new.

### Classes of change

- The table is "the owner's scheme" with five refinements by the agent, approved (plan 0.1, section 4.5). The owner's exact words for the scheme are lost.
- A stricter check is minor even if content must change: ruled "minor wins" (4dd5f5757). It closed a real overlap between two rows.
- A looser check is a patch (0933ff915): "IMO, a looser check should be classified as a patch. Because it cannot give rise to a failure in a project who bumps the version, so there is little to no reason to classify it higher."
- Only documented items count. The owner (b6878ddf L2437): "it is normal behavior for a project to have "documented breaches" on semver versionning. Here we took the opposite approach of semver only for documented items, which is more natural IMO when the project serves a specific purpose and use case".
  **They asked for this to be recorded**: "The important point to record is". The incident behind it (L2342): "I regularly had to prevent agents from building shims and retrocompat for internal only interfaces."
  It is recorded well in `design@methodology@consumer-interface-argued-from-goals`. versions-and-releases.md does not point there.

### Numbering under 0.x

- A minor change takes the second number. The owner had thought this usual practice, and on 27 November kept it "for now" and asked for a discussion (issue `a-minor-change-under-zero-x-may-take-the-patch-number`, fc6704be7). It is still open. I did not find their own line in the transcripts, so this rests on the agent's account.
- The subject says "the session ranked" one over the other. Nobody else did.

### Leaving 0.x

"For the 1.0 release: only happens on my word." (fdde69bec). First it also needed a list of issues, which the owner chose as "(A)" on 2 October, and dropped on 1 November (af5cd4914). In support of the current text.

### Compatibility and migration

Strong and in the owner's words (codex L69071): "agents tend to really excessively focus on preserving backward compatibility at all costs, or fallback to providing such migration tools", "this leads to overly bloated code that is less performant, less robust, and harder to maintain", "We also are in early 0.x stage." Also
codex L84521: "I think this is a key teaching that agents need to: identify need for migration and compatibility relative to last released version. This is something that reccurs quite a lot. This also applies to writing changelogs."

## 7. Changelogs

- Origin (e93f91485): of 7 commits after 0.1.0 that touched shipped files, one changed a skill with no entry. Hence entries on the branch.
- One changelog per crate is the owner's request (00eafce0 L4), for size and because it "pollutes changelogs of our lower level crates", then (L75): "a separate changelog per published crate is the only shape that makes sense ultimately. This is not just a size problem."
- For whom (L75): "The changelog is not intended only at agents bumping the pin in consumer projects, but also at project owners deciding whether to bump and when, or things like that." **The current subject speaks almost only of the agent moving the pin.**
- `klarch changelog` answers the owner's worry that reading by hand invites mistakes (L90). **They rejected the "no network" reason as the point**: "this is not a question of getting pin bump to be "network free" IMO", then granted that "the agent could be strongly sandboxed though, so the argument holds." The subject still gives the sandbox as a deciding fact. It is weaker than the text suggests.
- No references in a changelog: the owner's argument (L90): "the changelog is public facing documentation and thus should not be holding any reference to entries of the project, because they don't serve the readers in a particularly useful way", with a door open if a website renders them.
- A released section's content is fixed, its structure may change: used by the owner themselves (L4).

### Did it serve adopters?

| Move | What went wrong | Source |
| --- | --- | --- |
| thaum to 0.8.0 | An entry followed to the letter broke about a dozen passages | archives, W2 |
| thaum to 0.11.0 | Its procedure filtered on surface tags that the new changelogs dropped, and no entry said so | I1 |
| ventus to 0.11.0 | `klarch changelog` "worked at the first run" | klarch-workflow file |
| thaum to 0.12.0 | **The command could not run**, since thaum's extension did not compile against the new version and the entry saying how to port it was behind the command. The session used `awk` on the fetched sources | pending, W6 and C2 |

The last one is a gap in `changelog-the-pin-reads`, which has the project's own binary read the changelog.

## 8. Current arguments, one by one

**reaching-main.md**

| Subject | Support |
| --- | --- |
| main-is-guarded-by-a-ruleset | Owner's proposal and argument. No incident |
| the-merge-waits-for-a-successful-run-on-the-head | Strong: two measured lags |
| rebase-merge-alone | Supported. Omits that the owner would prefer a fast-forward |
| one-required-context | Facts of GitHub, one confirmed in run 46897519287. The rival is an agent's |
| blocking-jobs | Strong: owner's words. "The owner ranked the merge's wait above finding a defect" overstates it. They said the checks "only really matter at release time" |
| other-systems-on-each-pull-request | macOS strong. Windows on each pull request against a weekly run: the owner had suggested weekly, the agent argued against it, the owner agreed |
| weekly-cache-fill-on-main | Owner's pick. No measured gain. Its cleanup claim is false in practice |
| ci-trigger-shape | Strong |
| watch-the-head-run | Strong for the lookup. The 502 case is one session's report, not checked |
| post-merge-platform-read | Agent's proposal, agreed. It found a failure on its first use |
| no-operation-loses-content, history-edited-only-with-a-clean-tree | Real incidents. The owner narrowed the rule, see section 3 |
| a-stopped-rebase-keeps-its-message | Strong: two lines lost on a real branch, then reproduced (758f5b968) |
| scratch-worktree-outside-git-rules | Owner's ruling of 19 October, per loss-history.md. Not checked again |
| push-after-the-commits-check | One incident in thaum. "What a later fetch or review reads" is an agent's reason |
| no-branch-sha-is-cited | Strong |
| a-record-rides-on-a-commit-that-changes-a-file | Strong: two rulings lost |

**versions-and-releases.md**

| Subject | Support |
| --- | --- |
| version-lockstep | Owner kept it for lack of a signal. Crates.io cost is theirs, rivals are the agent's |
| versioning-policy | Owner's scheme and two rulings. "Size does not make a major" and the manifest test are approved refinements |
| skill-change-is-a-patch | Owner's scheme |
| zero-x-minor-takes-the-second-number | Weak. Belief of usual practice, open question |
| changelog-entries | Origin supported. The three tests were agreed in discussion (agent's account) |
| entry-owning-component | "looks right" (00eafce0 L75). Its long list of cases is an agent's |
| changelog-section-fixed-at-release | Fact of crates.io, and owner's use |
| changelogs-hold-no-citation | Strong: owner's argument |
| the-branch-writes-its-changelog-entries | One incident |
| changelog-reviewed-at-the-release | Strong, by results at 0.10.0 and 0.12.0. The subject does not cite them |
| changelog-the-pin-reads | Owner's worry supported. "Two facts defeat it" is overstated. Failed once |
| stays-at-zero-x | Strong |
| capability-cost-before-migration, migration-by-hand | Strong |
| publish-after-merge | Strong |
| release-platform-check | Owner asked how it is required. Good |
| owner-word-mechanism | Approved. The limit is stated honestly |
| owner-pushes-the-release-tag | Weak: one refusal, two later successes on request. The argument on a permission rule was never the owner's |
| owner-confirms-the-trusted-publisher | Fact: 403 without login. Used three times |
| publish-credential | Owner's choice. No incident |
| new-crate-placeholder | Strong: measured refusal by cargo, owner's choice |
| placeholder-at-the-merge-of-its-crate | Owner agreed. "Holds by construction" is refuted |
| partial-publish-rerun | Approved, never exercised |
| adopter-upgrades | On identified versions, the owner said "it kinda goes by itself" and "Not sure it is worth a record in a goal tbh" (codex L27742) |

## 9. What nobody weighed

- The cost of the strict up-to-date rule, apart from the ruleset as a whole.
- Whether the release needs its hand checks on package lists, order and shipped text. They came with the first release and grew by findings. No list here ever showed a stray file, as far as the four release retrospectives say.
- The interval of the cache run beyond the seven days, and whether the cache helps at all.
- What happens to placeholders when several crates come and go between releases.
- Why this repository keeps pull requests while thaum dropped them.

## 10. Facts worth keeping in grounding

Already in `docs/grounding`: skipped jobs count as success, checks match by name, scope and eviction of caches, 60 days for schedules, crates.io limits and removal.

I found these only in design text, issues or transcripts:

| Fact | Evidence |
| --- | --- |
| GitHub has no fast-forward merge. A rebase merge always makes new SHAs | Probe in 0a60241b1, docs in codex L98939 |
| A rebase merge takes at most 100 commits | codex L98789 |
| A rebase merge drops a commit that changes no file | a5cf14509 |
| The `--commit` filter of runs lags by 12 to 25 minutes or more. The rollup of the pull request does not | d0585b8d#2 L4200, L4265 |
| A macOS job with no free machine is cancelled after about 15 minutes, and the run then reads as cancelled or failed | 23 jobs, my count |
| A run can start 10 minutes after the push | d0585b8d#2 L4265 |
| A job of a pull request that ends after the closing saves a cache that the cleanup on closing misses | Section 2 |
| `cargo publish` refuses a crate that pins a version crates.io lacks, so new crates meet trusted publishing in a deadlock | 75e41f61d |
| gh before 2.73 fails on `gh pr edit` and changes nothing | 7de05d4d L428 |
| A stopped rebase drops message lines that begin with `#` | 758f5b968 |

## 11. Not established

- The owner's own words before 21 October, and the discussion of the version numbering on 27 November.
- The state of the placeholders on crates.io. I made no request there, since it would name the project to a service the assignment did not mention.
- How often `commits` or the clean-tree rule stopped someone for nothing, beyond the two cases named.
- The causes of two failed Linux checks. Their logs gave no clear test name in my search.
- Whether the Windows failures other than the redaction one would have hurt a user. I read only their failing test names.

Data used for the counts is in `work/` beside this file: `runs-*.tsv`, `jobs-*.tsv`, `prs.tsv`, `owner-all.jsonl` (all owner lines, private, do not commit).
