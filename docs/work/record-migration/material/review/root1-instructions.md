# Review of the Git, merge and release instructions (A) and of the agent-launching text (B)

Slot 3 at 016848da7. Old text at 9324fa767. B is 4d3a02b3f. I received one owner message through the
harness ("Q1505 yes thanks exactly what I had in mind") and nothing else of the discussion.

Questions given: (1) follow the delivered text on real tasks, (2) did the shorter Git section lose a warning
that matters, (3) contradictions and dead pointers, (4) is B consistent, does it push to excess, is "about ten"
clear to an adopter.

## What I tried

A scratch clone with its own bare "origin", main at da1777de8. The history tools there are that revision's,
not 016848da7's, whose check fails during the migration. I read the difference that matters in the source.

| Task | Result |
| --- | --- |
| First commit, `commits`, `push -u` | Works as written |
| Experiment on an edited, staged file | Undo by hand and `git restore <path>` both keep the staged edit. See finding 1 |
| Repair an older commit | Works after guessing `git commit --fixup`. See finding 3 |
| `move-commits --onto`, conflict in the assembled CHANGELOG.md only | Plan 0, `--apply` 0, both entries kept, `commits` passes |
| Same with a dirty tree | Refused, names the file |
| Conflict in a handbook page and its source | Refused, exit 1. Steps 1 to 4 by hand worked. `#` lines of the message survived. `range-diff` and `commits` clean |
| Wait-for-CI script, with a stub `gh` | 0 passed, 1 failed run, 3 conflict, 4 no PR, 4 no run, and it resumes after a `gh run watch` error |
| Remove worktree, delete branch | Works. I did not reproduce GitHub's rewritten SHAs, so `-d` refusing is untested |

Not tried: anything against GitHub, the Windows wait, the release steps, the full gates, an adopting project.

## Findings on A, most useful first

### 1. The look before discarding can show nothing while staged work is about to go (demonstrated)

guide.md "Look before a command that discards" advises `git status` and `git diff -- <path>`, and separately
advises staging a file before an experiment. After staging, `git diff -- <path>` is empty by design.

- I staged a real edit. `git diff -- f` printed nothing, `git status --short` printed `M  f`.
  `git checkout HEAD -- f` then removed the edit without a word. `git reset --hard` does the same.
- With the real edit staged and an experiment in the file, `git reset -- f` left the experiment and lost the real edit.
  The old section named this command first. The new list does not have it.

The table in `git-typed-by-hand` (reaching-main.md) makes it worse: "Nothing: go on". Only the reader who
looks at `git status` closely is saved. Teaching remedy: use `git diff HEAD -- <path>`, and say that staging
protects against `git restore <path>`, but not against `reset` or `checkout HEAD`. Committing protects against all of them.

### 2. "Commit anything else first, or ask whose it is" invites committing someone else's edits (credible risk)

An agent finds edits it did not make, in the principal checkout for instance. The text offers committing them first, and
the design table says it outright: "Something you did not write ... Commit it first, or ask". The reader puts another
session's half-done work on a branch, perhaps pushes it. review.md, "Collect the report", says the opposite:
ask the agent, else "Leave it alone ... since another session may be working there". Separate the two cases: your own
forgotten work can be committed, someone else's is left where it is.

### 3. Repairing an older commit lacks its first step and its exit (demonstrated)

- "Fold repairs into their commits: squash-scattered --fixups" does not say the repair has to be made with
  `git commit --fixup <commit>`. With an ordinary commit the tool answers "the range holds no `fixup!` ... commit".
  A reader recovers from that message.
- When a later commit touched neighbouring lines the fold was refused. "Rebase by hand" is given only for the move.
  Nothing says that a repair in a commit of its own is also fine, which the old integration.md did ("append or fold repairs").
  With interactive rebase unavailable in the harness, a reader may struggle to force the fold.
- `commits` passes a `fixup!` commit, and I found no gate that looks for one. A fold that was refused or forgotten can land on main.
  This is not new, but the refusal makes it likelier.

### 4. A hand rebase can leave generated files wrong in commits that never stopped (documented, not reproduced)

The four steps cover only the commit that stopped. `design@history@when-a-rewrite-stops` records a hand rebase after which
all 41 commits failed `commits`, because Git merged generated files without conflict. The guide's later
`commits origin/main..HEAD` does detect it, so nothing broken is pushed. But the reader then has a range of failures and
no hint that the cause is stale generated files. One sentence and a pointer to that subject would do.

### 5. "The commands keep the old head" is untrue for half the table (demonstrated)

`history` commands made backup refs. `git commit --amend` and `git rebase` made none. After the hand rebase
`ORIG_HEAD` held the old head. After an amend only the reflog does. The reader is told to compare with
`<old-head>` and to drop it, and may have nothing to compare with. Also "`git diff <old-head> HEAD` is empty" is
false for an amend that adds a repair: it shows the repair. Ask the reader to note `git rev-parse HEAD` first, and
say that an amend shows exactly what was staged.

### 6. Smaller points

- **`cargo klarch generate` deletes an untracked handbook page and overwrites hand edits.** I saw `mine.md retired`. Step 2
  covers an edit to a tracked page but its `:2:`/`:3:` comparison cannot show an untracked one. The old text asked for
  `git status --untracked-files=all`. Narrow case.
- **In a rebase `:2` is main and `:3` is your commit.** This is the reverse of what "ours/theirs" suggests to many. Say it in three words.
- **"On any other conflict it stops ... rebase by hand".** It also stops for causes a hand rebase does not cure: an unclean tree, main's own
  generated files being unreadable, a commit that would become empty. The tool says which. "Read why" is enough.
- **"Check each part with the checker of its last commit"** does not say how. The old text said "in a checkout at its last revision".
  The slot paragraph supplies the means, but the reader has to connect them.
- **Force push.** The guide allows it and names no command. `--force-with-lease` would protect a commit pushed from elsewhere. Not a loss, the old text named none either.

## Question 2: what the shorter section lost

Lost and worth having back as an explanation: the `git reset -- <path>` case (1), "append" as an alternative to folding (3), and
the untracked page (6). Lost without harm that I could find: the long list of forbidden operations, the draft-discard ban, `gh pr view` checks
before the merge (now `--match-head-commit` and the ruleset), and "not as a draft", since a draft is refused at the merge.

Pushing a broken commit: the `&&` advice, `;` and `tail` are all still there. Merging the wrong thing: the merge block's
three commands run on if pasted together, even when `merge-base` exits 1. As the text says, GitHub then refuses. The
new merge command is safer than the old one, since it names the head it expects.

## Question 3: contradictions and pointers

- guide.md against review.md on edits you did not make. See finding 2.
- release.md step 9 says "follow review guidance for the merge", and steps 3 and 10 send the reader to "the project's Git rules" for the pull request and the
  merge. Neither place describes them now. The Git section forwards to Contribute in its last line, review.md does not. Name Contribute directly.
- release.md step 3 includes `cargo klarch check --staged` among "the project commit checks". The guide has no such step. It has `cargo klarch commits`
  after the commit. Older than this change.
- release.md, placeholder removal: "after removing it from their script, which crates.io allows while..." now reads as if crates.io allowed the script edit.
- No citation to a removed subject remains in the four files, among those I searched for. No "point 2" or "point 3" remains in them either.
  published-crate step 4 agrees with release.yml and with the test in tools/xtask/tests/workflows.rs.
- AGENTS.md, guide and Contribute agree on starting, on opening a pull request early for Windows, and on not waiting for Windows.

## Findings on B

### 7. "About ten at the same time" is clear as a number and unclear as a purpose (credible risk)

An adopter reads: eight agents are running, I add five. That is thirteen at once, but no "one large launch". Two
readers would differ. Another sends three waves of nine over a whole record and rightly asks nobody, though the case behind the number was
such a search costing 2 to 5% of a weekly quota (`design@methodology@delegating-investigations`). The text
gives no reason, so neither can tell what the number protects. That is the first thing
`principle@teach-methods-before-rules` asks of a rule. A half sentence would settle it, such as "since a large launch can use a noticeable part of
the owner's quota". In Codex the limit is three at once by default, so the question hardly arises. The owner approved
this wording, so this is for the owner to decide.

### 8. "Their work costs no more than yours" says more than we know (owner-approved wording)

The design says "We have not compared the total price". investigate.md says that for a few lookups "briefing someone costs more". An adopter who pays per
token would find ten reviewers a real expense. The sentence can lead an agent to treat launches as free. The
next sentence, about what stays in context, carries the argument alone.

### 9. The check before the owner leaves no longer mentions agents (minor)

plan.md dropped "launch separately billed workers" from what to settle before autonomous work. AGENTS.md still requires permission for those, and now
also for a large launch. A session alone overnight can stop there. "Settle any gaps" covers it only in general.

### Is the rest consistent?

- **Discouragement.** I found no leftover in the methods, references or roles. investigate.md, review.md and recovery.md all prefer delegation and
  say no permission is needed. assessment.md's "Start with one question or a small batch" gives a reason other than cost.
  Roles still say "Launch other agents only if the assignment asks", which fits "As the main session".
- **Excess.** Needless launches are held back by "For a few lookups, briefing someone costs more", though only in investigate.md.
  Endless reviews are held back by "Once is enough", "Nothing obliges you to have them reviewed" and "stop and reconsider".
- **Teaching methods before rules** reaches our record and docs/principles.md only. An adopter's author.md
  says nothing of "what is enough" or "what stays open". The open issue teach-that-rules-serve-quality already says so.

## Worth keeping

The refusal messages of `move-commits` and `squash-scattered` taught me more than the guide did at each stop. The table in
`design@history@when-a-rewrite-stops` answers findings 3 and 4, and the guide does not point to it.
