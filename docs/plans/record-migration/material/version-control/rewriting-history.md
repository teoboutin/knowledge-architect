# Where the Git library and the history commands come from, and which problems were real

Read at 6e6121841 (pool slot 4), 23 and 24 December 2026. Scope: `crates/version-control/git` and
`crates/version-control/history`, apart from losing work, backups, the undo, the clean tree and ref writes, which
`loss-history.md` covers. The two commands still to be written are left out.

**The questions I was given.** (1) Which problems did someone have, and what did the owner ask, rule or reject?
(2) What was only feared, derived or never weighed? (3) Which alternatives were tried? (4) What did use show?
(5) What valuable knowledge is missing from today's record?

**Grades.** *Happened*: an incident with a place to read it. *Asked*: the owner's words, read with the question.
*Measured*: behaviour reproduced on purpose, with nobody shown to have met it. *Feared*: argued by an agent.
*Unweighed*: a choice I found no discussion of.

**References.** `7a1532b1 L556` means `cargo klarch transcript show 7a1532b1 --all-projects --from-line 556`.
`codex` stands for `codex:01a27ad6-b575-76d1-a4c6-9d7154ca0a42`. "Retro" files are in ~/Documents/retrospectives.
"Split plan" is `git show 00533a5ca^:docs/plans/milestones/component-split/README.md`.

**A correction to the first stage.** The sessions that planned and built the first slice still exist. They sit under the
project directory of a deleted clone, so only `--all-projects` finds them: `7a1532b1` (planning) and `04ad352c` (slice 1).
`loss-history.md` section 6 says they are gone. They hold the owner's answers to D1 to D6, Q1 and Q2, used below.

## The account in short

1. **The library exists because several tools read or change Git, and the owner wanted one tested way to do it.** He has
   said so in his own words. Today's record still says that nobody has argued it.
2. **The history commands answer a daily need.** Before them, agents wrote a new `filter-branch`, cherry-pick or
   `commit-tree` procedure each time, and some failed silently. Rewording is by far the main use.
3. **Non-interactive, printed first, concise, text only, generic**: all asked by the owner.
4. **Most of the low-level guards were found by building a repository that breaks them**: replace refs, grafts, NUL bytes, signatures,
   encodings, `log.diffMerges`, `diff.relative`. The measurements are sound. None of the 3317 commits here is a merge, or has a
   signature, an `encoding` header or a message that is not UTF-8.
5. **Several things useful in practice are missing or thin in the record**: how agents really edit messages, the blank line that
   a dumped message gains, the plan that shows only subjects, and how often the rebase mode works.

## 1. Why a Git library of our own?

### What was needed

| Date | What | Grade |
| --- | --- | --- |
| 5 Sep | A hand-written reader of `.gitignore` read the root file only and refused `**`, `?`, negation and classes. A one-line ignore rule could take a tracked document out of every check while the run printed `PASSED` (ca10a38eb). Git's own listing replaced it, asked from one module. | Defect of ours, recorded and reproduced. I found nobody who lost a finding to it. |
| early Nov | The owner, for the split into components: "history rewriting is quite common action that agents often struggle with because git is not very easy/convenient to use non-interactively. the most common is correcting a commit message, but other actions happen too, reordering or fixing a previous commit of the branch" (split plan, arg-1). | Asked |
| early Nov | Same message: it "would need both a model of git command, and a way to read tracked file and commit content, as a foundation for the actual commands" (arg-2). The agent then proposed `git` as a component. The owner approved the table. | Asked, then agent's proposal |
| 2 Nov | Library boundary, below | Asked |
| 20 Dec | The owner, commenting on our record of this very crate: the subject is "how to provide flexible access to drive git from rust code in a safe and well tested manner", which arose because "several of our tools need to read or modify git history", and the answer is "a centralised wrapper", with a principle so that future work goes through it. He added that "Give Git its own crate" "would not earn a record IMO" (codex L69463). | Asked |

The last row is the opening the new record needs. He called it "a truly clear and actionable narrative".

### What belongs in it

On 2 November the owner answered the draft goal of the component (acaba269b, 8c5a9248a; the session itself is gone, so
these are the agent's reports of his rulings, confirmed by the retro of component-split-git-out, "Things the owner corrected").

- An operation of several Git commands still belongs to the library if it can be stated in Git's terms.
- **He rejected counting how many tools need an operation**, "since it moves design and code after the fact".
- A step that decides for a tool's own matter stays in the tool.
- He asked why tests and the gates' Git command had been ruled out as users, and admitted them.
- "Tested on its own" was left out of the goal.

The goal was removed with all component goals on 10 November (1561d6125). Its reasoning fell into
`issue@git@whom-the-git-library-serves-and-why-no-tool-wraps-git-have-no-argued-head`. **The rows above answer most of that issue.**

On 6 December he also said that an unused function need no longer stay public, now that the crate is internal
(b6878ddf L9865, "To consider later anyway").

### One consequence that did happen

`mutate` ran Git by itself, with the caller's environment. A `--patch` run started by Git in a linked worktree left
`core.bare = true` in the main repository, and `git status` there then failed (b8ad81e38, 24 November). A
reviewer met it, not a user. It is the best concrete example of why a second wrapper is a risk. `mutate` now copies the list of
variables and still does not use the library.

### Alternatives

- **The checker's Git module made public**: discussed on 2 November. Refused, since each tool would then build the checker.
- **libgit2 or gitoxide**: *unweighed*. The names occur in our history only for a Windows build table and for how
  gitoxide splits its crates. Nobody compared a library with running `git`. The record should say so, not invent a reason.
- **One module or one module per domain** (5 December): from a rule on file size. No problem met.

## 2. How Git is called

| Choice | What stands behind it | Grade |
| --- | --- | --- |
| Remove `GIT_DIR` and four like it | Issue `git-environment-variables-redirect-the-walk`, reproduced on purpose. The `core.bare` case shows that the same cause does damage. The owner agreed that a project found only through these variables is not covered (00ce06f73). | Measured, plus one reviewer incident in a sibling |
| Keep `GIT_INDEX_FILE` | The owner wanted `check --staged` usable from a pre-commit hook (9be9bdb00, reported by the agent). Measured: under `commit -a` the variable names the only index that holds the tree being committed. | Asked, measured |
| Refuse `GIT_INDEX_FILE` elsewhere | Derived by agents for `init`, slots and history. | Feared |
| Pin the per-user ignore file | A reviewer's finding of 5 September (36b4c1245): the checked files depended on the developer's home. | Measured |
| Paths as bytes on Unix | Same review: a file name that is not UTF-8 left every check while the run said `PASSED`. | Measured |
| `/` in paths on Windows | The owner asked for the Windows port (1e82b811 L4). The refusal of `\` was read in Git's source and not run. | Asked (the port), read (the reason) |
| Input written from a thread | A batch of 50 000 paths hung for ever (2accbafa2). "This repository is far below that". | Measured |
| `-z` for blob requests, which sets the 2.38 floor | Names holding a newline. Constructed, then repaired twice (d18e83c3a). | Measured |
| `gc.auto=0` on writes | Carried from triocfd. The first stage found that it changes nothing. | Feared |
| Failed Git is an error | Issue e7c6064f2, found by reading. Still open for `rev_parse`. I found no wrong verdict in use. | Feared |

**The owner limited the hook argument, and the record lost it.** On 5 December he wrote that "our git crate has no reason to assume that the
command must always work when used during a precommit execution. It is something for callers to determine and control IMO", and offered
an option set by the caller, "If (b) is easier, then no need" (7a1532b1 L556). Building trees without an index won, so the option was not built. Today's record mentions "an argument
no head records" and does not say that it is his. The goal behind the hook left on 10 November. I found no pre-commit hook in the
checkouts of this project, thaum, ventus or rootpoint.

### The machine's own configuration is a real source of trouble, in tests

- 21 October: a CI runner probably trusted every repository, and a test failed (e763a3d2d).
- 7 December: Windows CI turned `\n` into `\r\n` and broke a test after the merge (retro history-replay-and-gather, P3).

Both hit our tests. Neither hit a user through `log.showSignature`, `log.diffMerges`, `diff.relative` or `diff.renames`. Those were found
by setting them on purpose (4cd205f3f, 4612b8db4).

### Which Git versions?

- **Happened.** On 7 December the tests ran in a cloud container with Git 2.43.0. 47 failed, 44 of them because
  `git checkout --detach` refused `--end-of-options`. Every slot take would have failed too (7ad09e861, 19bda7436).
- **Asked.** "For git we need at least 2.43.0 support, because ubuntu 24 comes with it. Earlier is not vital." (4e3e57ce L725)
- **Derived.** 2.36, then 2.38, for a NUL-separated option. 2.40 for `merge-tree --merge-base`. The owner approved
  asking 2.40 of projects as an agent's default (D2, 7a1532b1 L1980).

The record keeps the first half of his sentence ("cannot rise above 2.43.0") and **leaves out "Earlier is not vital"**. That half is
what allows one floor in place of two, and removing the code and the test with a fake `git 2.39.5` that defend older versions. Bring that to the
owner. I propose it, he has not ruled it.

He also ruled where the reason lives: the argument for 2.40 in the git crate, and in the setup text only a comment (5745f51d L7796).

## 3. Why commands to rewrite history?

### The need, before the commands

| When | What went wrong | Source |
| --- | --- | --- |
| 7 Oct | **Three scripted rewords failed silently.** An empty diff looks the same for a reword that did nothing. The procedure gained a `range-diff` check. | f89e2d503 |
| 19 Oct | `rebase --continue` deleted two `##` lines of a message. | 95a179f52, reproduced in 758f5b968 |
| 1 Nov | A count of reworded commits read 0 where one had changed, from a wrong pattern. | retro narrowed-goals (workflow), C3 |
| 1 Nov | A scripted todo stopped twice on a generated index and left a later one stale. | issue `no-published-command-...`, `b29ea18bd^` |
| 1 and 2 Nov | thaum: a first cherry-pick replay amended the wrong commit. | same issue |
| 14 Nov | thaum: three agents wrote three procedures. One lost five heading lines. The harness refused `rebase -i`, and `GIT_SEQUENCE_EDITOR` in a subagent. | same issue; retro announced-store-slice (workflow), W3 and C1 |
| 26 and 27 Nov | Hand filters again in five or more sessions. | retros citation-free-slice, casting-modes-slice, changelog-command-slice and others |

*Happened*, many times. The owner's opening adds the cause: most methods "are more based on interactive tools for humans" (7a1532b1 L7).

**Part of the demand came from our own rules.** The old workflow put the record of each review round in one
exact commit message, which "forces history edits", once over nineteen commits (retro per-crate-changelogs-conversion, W3). Message checks and
bans on citing a SHA added more. Those rules are mostly gone. The number of rewords below reflects that period.

**The lasting need** is his of 21 December: "it is important to commit often during work", and it is good practice "to make history
readable before contribution". The two "are not always compatible, which further justifies the need of rewriting" (codex L87973).

### Which tasks, and why these

- He took in the whole table of the old tool, five commands beside the three tasks already accepted: "yes, take the whole table in here" (7a1532b1 L556). This was a real choice by him. The reasons per command are not his.
- In his opening message he said that "right now" only the message rewrite was useful, and that the others would become needed with a goal on easier
  review (7a1532b1 L7).
- **The commands are generic.** They "cannot be enough to bring the history to a good shape, because this needs judgement and mechanical tools have no judgement" (L441).
- **Not built for merge commits**: "agreed the tool is not built to serve merge commits" (L836).
- **No help for a rebase someone else stopped**: "otherwise there would be no end to the amount of cases we'd need to handle" (L993).
- **Usable in any repository.** He has klarch installed for his user and wants the same command elsewhere (L556, L600), and repeated it on
  17 December (codex L27742). A goal was reworded for it. I found no real run in a project without our manifest yet.
- **One crate, modules inside**, since the subcommands "share most of the design" and have one purpose (split plan, arg-34).
- **The name `history`**, not `rewrite`, since the scope includes queries (L7).

### What the old tool was for

git-history-tools (initial commit 1 November), then `tcfd history` in triocfd. Its users were different: a maintainer cleaning a contributor's branch
before a merge, by people with "basic git skills", with large files added and removed (triocfd docs/design/history.md, "The purpose of the group"). That explains
`list-large-paths`, the two commands not yet ported, colour and completion. `reword` was added there on 27 November for agents: until then an agent used an empty commit and three steps (b326fdc35 there).

The owner proposed using it as the reference for a port, because its tests were "worked over adversarial reviewers" (L993). This is also how its guards
arrived here without a new reason. He set three limits (L1014), for this milestone only (L1021):

- What one project's history holds "is no fact a design decision here can rely on". So my count of 3317 commits shows that nobody here
  met a case. It does not show that no project will.
- Facts about `git filter-repo` belong to that tool, and may need checking again.
- Performance is measured in plausible conditions. "A branch will never be 1000 commits over main for example."

## 4. How a rewrite works

### Merge each commit without a checkout, not a scripted rebase

- *Agent's proposal, "agreed"* (7a1532b1 L554, L556). Reasons given: nothing left half done, no checkout, no hooks, no shell editor on Windows.
- **What is supported.** The harness refusing interactive rebases, and lost `#` lines, both happened. "No hooks" and "Windows" are derived.
- **Alternatives.** The old tool really used a scripted rebase. `git replay` was read about only: experimental and needs 2.44. `filter-repo` and
  fast-import were set aside in triocfd, after a trial in which filter-repo repacked and removed the remote.
- **Tried.** On five constructed histories the result equals a scripted rebase, apart from one case refused on purpose (328c4861e).
- The accepted cost: a conflict cannot be resolved inside the tool.

### Conflicts and generated files

- **Asked.** He turned the agent's default around: in a project using our tool, regeneration "would always be required, else the changed history would
  not pass gates" (L556). He expected conflicts here "more likely due to the generated indexes". Agreed on the hook (L600).
- **It has worked.** I found three real conflicts resolved by regenerating an index: 15b9dba3 L3967, f4329053 L2976 and 4e3e57ce L3909.
- **Feared, then a real defect of ours**: the first version could commit conflict markers in a generated file. A reviewer found it before the merge (cf1143cf6).
- **A limit met in use.** thaum, 14 December: joining an incomplete commit with the one that completes it was refused, because the
  regeneration reads the intermediate tree. The session used `git reset --soft` (36b6675f L1004; retro pin-move-0-12 (workflow), C1).
  **I found no issue for it here.**
- **Another one.** A hand rebase after a refusal merged an index without stopping. All 41 commits then failed (retro structured-findings (workflow), C2).
- **The refusal message misleads.** When an authored file conflicts too, the text speaks of an "incomplete model" (4428a073 L2685, f4329053 L3546). The cause is the
  authored conflict. I infer this from the paths it lists.

### Fold and rebase as modes

- **Fold.** The owner doubted it: "isn't there already a way to easily do that with a simple, short oneliner git command ?" (L556). The agent named four gains. He
  answered "take it, you've shown there is added value on 4 aspects" (L600). Three have an incident behind them: the refused editor, no check, the lost `#` lines. The stopped
  rebase does not.
- **Rebase.** He never asked for it. He accepted it as harmless: "I expect it to be rarely useful, because it has high chances of running
  into real conflicts" (L3560). **Use says otherwise** (section 6). The record still gives only his forecast.

### Raw commit objects, signatures, encodings, message rules

| Choice | What stands behind it | Grade |
| --- | --- | --- |
| Rewrite the raw object, not `commit-tree` | From triocfd. Keeps every header. The message staying intact is backed by the lost lines above. Other headers: nobody had one. | Carried. Partly happened |
| Drop signatures | A plan reviewer's finding (7a1532b1 L1927). | Feared |
| Report dropped signatures | None. The record already says so. | Unweighed |
| Refuse a NUL byte | From triocfd. | Feared |
| Refuse an empty message | From triocfd, and Git does the same. | Unweighed |
| Refuse another `encoding` header | From triocfd, which counted none in 5931 commits. | Feared |
| Refuse a message that is not UTF-8, and mixed encodings in a fold | An agent's question from reading Git's manual. On 21 December the owner told a session to decide it, then "fix the squash-scattered encoding defect next" and "agreed" (2e17e4c7 L6, L495, L525). 15 mutations and a long design followed. | Asked (to close the issues). The problem itself is constructed |
| Read stored objects despite replace refs and grafts | From triocfd and reviewers. | Feared |
| Refuse a commit left empty | See `loss-history.md` 1.9. | Neighbouring incident |
| Build trees with `mktree`, not a temporary index | Chosen to avoid touching the text on `GIT_INDEX_FILE`. | Derived from the record |
| Check a replay before the move, with patch ids | Agent's premortem, cause 3. Its first version refused correct rewrites (cf1143cf6). | Feared |

The encoding work is about the newest and the most polished text of the two crates. It shows that a clear record does not mean a frequent problem. It is safe
to keep the code, and to give the text a few lines.

## 5. What the commands ask and print

- **Plan first.** The owner was unsure what suits an agent, "But I would argue for a reading of the plan in any case though, to avoid mistakes" (L556, see also `loss-history.md` 1.13). *Asked.*
- **Concise, no colour, text only.** "I think the tcfd outputs are a bit too verbose." Colour "was mostly for human users". "only a text output seems truly needed" (L556). *Asked.* The record
  presents the lack of JSON as the session's assumption. It is his answer. He repeated the idea for the checker on 7 December (a3408280 L213).
- **Base.** The agent proposed a required argument. He preferred "something that the knowledge-architect manifest can declare" (L556). On 14 December he moved it from `[history]`
  to `[project]`, since it "would gain a more generalized meaning" (613e6f6b L15). *Asked.*
- **Show when the base last moved.** From triocfd, where a stale local branch changed an answer from 33 dead paths to 34 (7ad82b199 there). *Happened elsewhere.*
- **Shallow clones, no merge base.** Measured at the design audit. Nobody met it. The matching defect of `commits` (35f9aefc8) is constructed too.
- **Resolve a revision once.** A reviewer's finding. *Feared.*
- **No refusal when another ref points into the range.** "this refusal would block intended use case if permanent worktrees of the pool are sitting right ? Do not keep it" (04ad352c L6139).
  *Asked*, and checked in this repository.
- **Messages from files.** The agent proposed to drop the old tool's edit options and count about 20 tests saved (D5). **The owner agreed only "for this slice"**, asked for a list to triage, and
  added "I do think at least filter and replace would actually be useful to agents. The tcfd shape of this command was designed specifically with agents in mind" (04ad352c L1173).
  The issue exists, softened to "would be useful". The design speaks of a ranking by the session and leaves his reservation out.
- **`list-large-paths`.** He wanted LFS support kept and the size settable in the manifest (same line). Both wait in an issue.
- **Gather at the oldest commit, joined messages.** An agent's default (D7), "agreed" (5745f51d L1064). No reason of his.

## 6. What use showed

I read every shell call of the Claude main sessions on this machine that ran a history command, with its result
(`use.py` in this directory; repeated copies removed). It includes some trials in scratch repositories. Results
sent to a file are not all visible, so the counts of applied runs are minimums. Codex sessions are not counted. They used `reword` and `move-commits` too (codex L2452, L6393).

| Command | Calls | Runs seen to apply | Sessions seen applying |
| --- | ---: | ---: | ---: |
| `reword` | about 274 | 118 | 34 |
| `squash-scattered`, nearly always `--fixups` | about 58 | 16 | 6 |
| `move-commits`, nearly always `--onto` | about 62 | 11 | 10 |
| `list-large-paths` | no real run found | | |

- **The commands replaced the hand procedures.** In calls typed by main sessions between 24 November and 7 December I count about 93 with
  `filter-branch`, 16 with `rebase -i` and 24 with `--autosquash`. After 7 December, 0, 0 and 5. Copied sessions may inflate the first figures. Cherry-pick and
  `commit-tree` remain in small numbers.
- **thaum uses the commands too** (16 applied runs seen, mostly `reword`).
- **The rebase mode is not rare.** Of 20 plan or direct runs with `--onto` in working sessions from 7 to 21 December, 14 were accepted and 6 stopped on a conflict, each with an authored file in it. Each stop that I followed went to a hand rebase and cost one failed call.
- **Agents do edit messages rather than write them.** 157 of 275 `reword` calls also run a script or a substitution in the same command, and 68 dump the old message there. This is what `--replace` and `--filter` were for.
  It supports the owner's reservation, and gives the triage the evidence it lacked.
- **The dump adds a blank line, and that was met.** On 7 December every prepared file ended with one blank line too many, because `%B` adds one. The plan showed subjects only and said it "would succeed". A diff made
  by hand found it (retro history-replay-and-gather (workflow), C1). **triocfd had foreseen this exact case** and trimmed the end of the message (its section 3.6.8). The port keeps every byte, with
  the reason "normalises no message" (c79a25a49) and no word about that warning. 197 of 3317 commits here end with an extra blank line or without a newline, 147 of them since 6 December. I did not establish which tool wrote them.
- **The plan hides bodies.** Same finding. It asks for a diff of each message. I found no issue. The three undos in `loss-history.md` 1.2 include two damaged bodies, which such a plan would have shown.
- **`list-large-paths` found no user here.** In triocfd it was used on real branches. The need belongs to another kind of project.

### Chains of repairs

| Subject | Commits | What they show |
| --- | --- | --- |
| Who still holds a backup | 91133fa54, 852f3b8e5, c338e9d38 | First stage. All constructed. |
| Heads of slice 1 | e9be11990, 82853c014, f0b9e729c, 0cf96751d, 3aa8af61d | Five re-reviews of texts, no change in behaviour. The owner: agents "must not be applying the checks of the design standard before writing heads" (04ad352c L5494). |
| `added_blobs`, `write_tree` | cd9c0af9f, 893d2d7f8, 4cd205f3f, e47b3ab4c | Reviewers against odd trees and settings. It serves the command nobody has used here. |
| Plan promises what `--apply` does | a4a722724, 8a992c3f8, af94c17ec, af9d1073c, c189aa577 | See below. |

The fourth is worth reading. On 6 December a plan could accept a malformed commit that `--apply` refused. The owner answered that report, together with the backup case: "TBH I think you are taking the 'no content loss' findings a bit
too seriously here. These cases are fairly implausible" (04ad352c L4606). The agent answered "no code change" for both (L4614).
**Half an hour later both checks were in the code anyway** (c338e9d38, af94c17ec). A record reviewer had found that writing down the
accepted limit "contradicts the record", which said that no command loses content, and that three lines of code were cheaper than
changing that text (L4859). So a rule in the record overrode the owner's judgement, through a review. The second check still
carries a long passage in the design. His remark is six days older than the earliest limit listed by the first stage.

The general form of the principle, that a plan's exit 0 should hold, is useful: agents act on it at once. 52 calls ran plan and `--apply` in one command.

## 7. Who weighed what

**The owner decided**: the set of tasks; generic commands; no merge commits; no foreign rebases; use outside our projects; plan first; concise text, no colour, no JSON; the manifest's base; regeneration;
no refusal for other refs; Git 2.43; the boundary of the library.

**The owner agreed to an agent's default, with no reason of his**: merge replay; raw objects and `mktree`; dropped signatures; asking 2.40; the gather's place and message; `history` in a nested repository (04ad352c L4195, "q1 default").

**Nobody weighed**: running `git` against a Git library; the report of dropped signatures; the refusal of an empty message; whether to keep the final blank line; `gc.auto=0`; two version floors after his answer on 2.43.

## 8. What today's record claims that I could not support

I read the design of both crates after sections 1 to 7 were formed.

| Subject | Problem |
| --- | --- |
| `design@knowledge-architect@git-crate` and the issue on whom the library serves | Say that no one argued why tools share the library. The owner did, twice (section 1). |
| `design@git@index-file-variable-kept` | Says his argument of 5 December is one "no head records", with no author. Long passages on operations refusing the variable have no incident. |
| `design@git@git-floor-for-commit-trees`, `design@git@merge-replay-needs-git-2-40` | Defend versions he called not vital. |
| `design@git@git-output-read-in-a-form-no-configuration-changes`, `design@git@stored-objects-read-whatever-replace-refs-and-grafts-say` | About 130 lines of scripts together. Good grounding, no problem behind them as design. |
| `design@git@paths-to-git-with-slashes` | Its Windows reason was read in source and "not run". The issue on its title is right. |
| `design@git@operations-in-modules-by-domain` | An argument about file size and review rules. |
| `design@git@trees-written-without-an-index` | Its reason is that the other choice "strains" another text. |
| `design@history@fold-and-rebase-are-modes` | Uses the fold's four gains for the rebase as well, and keeps a forecast that use contradicts. |
| `design@history@reword-takes-each-message-from-a-file` | Presents a temporary agreement as a settled ranking, and omits his view and the blank line. |
| `design@history@history-prints-text-alone` | Calls his answer an assumption of the session. |
| `design@history@taken-in-history-tasks` | Right that he took the table. "Rival: the three earlier tasks" was never a proposal I could find. |
| `design@history@report-before-apply` | Right on the principle. The part on malformed commits goes against his remark. |
| `design@history@a-revision-is-resolved-once`, `design@history@every-command-refuses-the-index-file-variable-at-the-entry`, `design@history@a-replay-is-verified-before-the-move` | Only constructed cases. The last also refuses some correct rewrites, across a rename. |

**What the record led me to that I had missed.**

- The lock and slot operations sit in the Git library (`design@git@lease-file-owner`, `design@git@slot-operations`). They belong with the pool's part.
- `git worktree lock` checks and then writes, so it is no lock between two sessions. Useful knowledge, measured only in part.
- What a fold does with `squash!` bodies and fixups placed before their target. Carefully tested against Git (cf81e8f94), and hard to find elsewhere.
- The handbook exception: a conflict confined to AGENTS.md is not resolved by regeneration, since the generator may teach a method its author never saw. This is a sound limit.
- Allowing a dirty tree in `reword` matters for its printed undo, which must not be `reset --hard`.

## 9. Valuable knowledge missing from the record

1. The owner's account of why the library exists, and his rejection of counting users (section 1).
2. The incidents before the commands, above all **the reword that silently did nothing**. It explains why the result must be shown, better than any constructed case.
3. "Earlier is not vital".
4. That exact-message rules created part of the demand, and which need outlives them (commit often, present cleanly).
5. How agents edit messages, the blank line, and a plan that hides bodies.
6. That the rebase mode works in about two cases out of three, and what happens after a refusal, including an index merged without a stop.
7. The two unrecorded limits: a squash over an incomplete commit, and the misleading refusal text.
8. Whom the old tool served, which tells which of its guards had a user.
9. The `core.bare` incident as the example for a shared wrapper. It is only in an issue today.
10. That a Git library was never compared with the `git` program.

## 10. A possible shape

My suggestion, not a finding. Questions a contributor would bring:

- *Git library*: How do tools use Git without each writing a wrapper? What may differ between two machines or callers? Which Git versions must work? How do we change commits without a checkout?
- *History*: What do agents need when they change past commits? How do they know that the result is what they meant? What stops a rewrite, and what then? Which work did we leave out on purpose?

The scripts on `%B`, replace refs, grafts, `log.diffMerges`, `diff.relative`, `--topo-order`, shallow clones and encodings fit `version-control`'s grounding. `design@git@commits-rewritten-from-the-raw-object` and the two on encodings can share a few lines.

## 11. Tests met on the way

I ran none. Backed by something real: the tests on `#` lines and messages kept whole, `a_reorder_regenerates_each_index_and_passes_commits`, `autosquash.rs`,
and the tests on `detach_at` with an old Git. Only a constructed case or a mutation behind them: `git_too_old.rs` (a fake 2.39.5), those on grafts and replace refs, those reading
`gc.auto=0`, `a_message_holding_a_nul_byte_is_refused`, `a_changelog_line_the_parse_cannot_read_stops_the_rewrite`.

## 12. What I could not establish

- Sessions before 24 November are gone. The rulings of 1, 2 and early November come from commits, the split plan's verbatim quotations and retros.
- Whether a user of another project met a signed or encoded commit.
- Which tool wrote the messages with an extra blank line.
- How many rewrites Codex applied.
- Whether the refusals counted in section 6 would have succeeded with a plain rebase. Two that I followed (4428a073, f4329053) stopped there too.
- I read triocfd's design in part and none of its sessions beyond the use counts. "From triocfd" means that the guard is there, not that I know its origin.
- Owner lines were found by keyword. A remark in other words can be missing.

## 13. For the page on migrating

- **Search every project directory.** Work done in another clone hides from the default search. Two sessions declared lost held the answers to eight open questions.
- **Read the answer for its time limit.** "Agreed to drop them for this slice" had become a ranking.
- **Look at the half of a quotation that was left out.** "Earlier is not vital" permits more than the half we kept.
- **Count what the tool was used for.** It contradicted a forecast, confirmed a reservation, and showed a command nobody runs.
- **When code is ported, ask whom the old tool served.** Its lessons may be lost (the blank line) while its guards all arrive.
- **A need can be made by our own rules.** Ask what remains of it when the rule goes.
- **Look for code written to keep a text true.** Twice here a guard exists because accepting a limit would have contradicted a design entry.
