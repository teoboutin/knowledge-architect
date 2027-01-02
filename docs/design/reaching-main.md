# How work reaches main

Main is what every session starts from and what we publish. Work gets there
through a pull request on GitHub. The commands are in
`path@agent-config@guide.md` and, from the pull request on, in
`path@agent-config@handbook-src/integration.md`. These subjects explain why
they are what they are.

## Which rules does GitHub enforce, and which rest on us? `subject:main-is-guarded-by-a-ruleset`

Agents integrate their own work here without asking each time. When the repository was
created in October 2026, the owner chose to let GitHub refuse a bad merge, since "our workflow
requires a PR with passing CI" anyway. We know of no accident behind the choice.

### What GitHub refuses

One ruleset covers main. Nobody can bypass it, the owner included.

| It requires | What that gives us |
| --- | --- |
| A pull request | Nothing reaches main by a push, not even by accident. |
| The check named `check`, on a branch that contains main | The files CI judged are the files main receives. |
| A linear history, with rebase as the only merge | The commits that were reviewed arrive one by one. See `design@knowledge-architect@rebase-merge-alone`. |
| No force push and no deletion | Published history stays. |

`gh api repos/teoboutin/knowledge-architect/rulesets` lists it.

### What nothing refuses

- **An independent review.** GitHub asks for no approval.
- **Reading the result on Windows** after a merge. See
  `design@knowledge-architect@blocking-jobs`.
- **The changelog entry** that a change needs. See
  `design@knowledge-architect@changelog-entries`.
- **A version tag.** Anyone who can write to the repository can push one. It publishes nothing
  without the owner, as `design@knowledge-architect@publish-after-merge` explains.

A session usually acts with the owner's own GitHub login. GitHub cannot tell
them apart, so none of this protects the project from an agent that means to go around it.

### What requiring an up-to-date branch costs

When two branches are ready together, the second has to rebase and wait for
another run. Among 88 pull requests of December 2026 this happened six or seven times,
at about five minutes each. We found no case where it caught two changes
that broke each other. Nobody has weighed this cost apart from the rest. A
much slower check, or many contributors, would be a reason to.

### Other projects can do without pull requests

Another project of the owner started from the same rules and dropped pull requests in October
2026. Its CI took over ten minutes, the free minutes would have run out, and GitHub would not
enforce the check on a private repository with a free plan. The owner added "I don't read the PRs or use
them at all". Nobody wrote down why this repository kept them. It is public, so its minutes are free and the
check is enforced, which we take to be the difference. The handbook proposes
a local merge to a new project, because it often has one contributor and no
CI yet.

## What does GitHub do to our commits when it merges? `subject:rebase-merge-alone`

We divide a branch into commits so that its changes of code can be read one by one, per `design@methodology@one-commit-for-the-records`. A squash would fold them into one, and a merge
commit would break the linear history. That leaves GitHub's rebase merge.
It gives main the same files and messages with three surprises, established in
`grounding@knowledge-architect@rebase-merge-result`.

### A commit gets a new identity

So a SHA from your own branch means nothing once it is merged. Name the
commit by its subject, in documents and in messages. A comment here once cited "a SHA
main never received". The owner then asked for a check, and `commits` refuses such a
citation, as `design@check@branch-shas-are-refused` describes. A SHA already
on main is fine. A saved conversation may quote any SHA, since nobody follows it from there.

Git may also not recognise the branch as merged. Before deleting it, compare its tip
with the head that GitHub reports as merged. The name alone does not show
whether someone added work in between.

### A commit that changes no file disappears

A pull request of eight commits once gave main six. The other two were empty and held
rulings of the owner in their messages. If a message has to survive, give it a commit
that changes a file.

### More than 100 commits are refused

One branch reached 249. Count them before the end, and leave room for repairs. Group commits that
belong together. Before you do, look for plans and reports that exist only in the
middle of the branch, since a grouping can erase them. Splitting the branch at some number can
put unfinished work on main.

### Check a commit before you push it

A message reaches main as it is and cannot be corrected there. The gate `commits` refuses a bad one before the merge,
`design@xtask@checking-contribution-history`. An amend repairs it more easily while it is the newest commit and nobody else has it, so run
`cargo klarch commits` first and look at its result before the push.
Agents have pushed a failed commit several times by joining the two with `;` or by
sending the check through `tail`. After `;` the shell runs the push whatever the
check found. After a pipe it depends on a shell setting that not everyone has. Use `&&` on the plain command, or two commands.

Reports from November and early December 2026 describe about twenty such commits and pushes in two
projects. All were repaired before the merge, by an amend or a rewrite of the branch. A warning read at the
start of a session does not prevent them all. This repository already had this rule in its root instructions
when its own cases happened. It is now in `path@agent-config@guide.md`. The default Contribute method has
carried a similar warning since 24 December, which a project that replaces that section, as we do, does not receive.

A Git hook would stop them whatever the shell joined. It has to be installed in every clone, as
`design@check@one-command-judges-messages-after-the-commit` explains, and would repeat a check that
contributors already run. An agent judged that too much for a mistake that was always caught.
The gate now also keeps such a message from main. Reconsider if one can no longer be repaired on its own branch.

### We would take a fast-forward

The owner would prefer that main receive the commits unchanged, and GitHub offers no such
merge. A push from a checkout would do it, and the ruleset refuses pushes. An agent once
argued that main must receive the very commit CI tested. The owner answered that this took
the idea "far too litterally". The same files are enough.

- `relies-on` `grounding@knowledge-architect@rebase-merge-result`

## When does CI run, and which result lets us merge? `subject:when-ci-runs-and-which-result-counts`

Until December 2026 a branch had a draft pull request from its first push, and CI
skipped drafts. GitHub reports a skipped job as a success. Of 1,033 runs, 787
were skipped, and agents that waited for "the run" kept stopping on one of them. The owner had seen it
"on every PR and session", and added that they never look at a draft.

### Open the pull request when the work is ready

CI then runs on every push to it. The owner saw "little value in CI running over such intermediate
states". The gates have already passed on the machine where the work was done, so
CI rarely finds anything new on Linux. It shows that what was pushed is what was tested.

This can be late for Windows, whose defects only CI shows. Twice in December 2026 a test written before the review began failed
there after it. One was on the branch of the worktree pool, which failed twice, and the other ended 29 seconds after its branch had merged. The causes were
the line endings Git writes on that runner and a path spelled with another prefix. Each repair meant one more run. The owner had asked to
open the first of these pull requests early. When a branch touches paths, processes or line endings, do so.

Starting CI by hand, or when a draft is marked ready, was the owner's first idea. GitHub's
rules defeat both. A run started by hand satisfies no required check, per
`grounding@knowledge-architect@which-github-checks-satisfy-a-merge-requirement`, and the event for "ready"
does not fire again at the next push.

### Wait for the check of the commit you pushed

The result that counts is the check `check` of `ci.yml` on the head of the pull
request. If CI ran more than once on that commit, the latest run counts, and an earlier success does not. Several other questions look equivalent and have given wrong answers.

| Question | What went wrong |
| --- | --- |
| The latest run of the branch | Just after a push it is the run of the previous commit. |
| `gh run list --commit <sha>` | It listed nothing for 12 minutes, and once for over 25, while the run existed. |
| The exit code of `gh pr checks` | It waits for Windows too, which blocks nothing. |
| `gh run watch` ending with an error | GitHub's server failed once while the run went on. |
| `gh run view --exit-status` | It exits 0 for a cancelled run. |

A pull request that conflicts with main gets no run at all, so a wait
without an end would never finish. `cargo x ci-watch` stops in that case, and after three quarters of an hour without
a result.

Sessions used to write this loop themselves and got it wrong many times, so it is a command with tests,
`path@xtask@src/ci_watch.rs`. It does not merge. GitHub already refuses a merge that lacks the check or a part of main, and
whether the work is ready depends on the review.

It asks every half minute. `gh event listen` can wait for the end of a check instead. Its help in version 2.107 says that events
from before it listens, or from while it is disconnected, are lost. The command would still have to ask for the state and have an end, so we kept
the simple loop. We have not tried the other.

If the check is red over something you did not touch, `design@knowledge-architect@blocking-jobs` lists
what to look at.

### One job carries the name that GitHub looks for

GitHub matches a required check by its name alone. Only one job may therefore be called
`check`, and it runs its steps itself. A job that calls another workflow is
reported under a longer name, such as `check / gates`, and every pull request would wait for a name that never
comes. This is why `ci.yml` repeats two steps of `gates.yml`. A test in
`path@xtask@tests/workflows.rs` compares them.

The name also stands in the ruleset, which the owner changes by hand. A pull request that renames the job no longer
reports the old name, so GitHub refuses that very pull request. Agree with the owner on the moment before renaming it.

- `relies-on` `grounding@knowledge-architect@which-github-checks-satisfy-a-merge-requirement`

## Which systems must pass before a merge, and which before a release? `subject:blocking-jobs`

Agents develop here on Linux. Projects that use the tools may build on Windows or
macOS, which `design@knowledge-architect@platforms-served` promises. Checking everything
before each merge kept everyone waiting for the slowest machine.

| When | Linux | Windows | macOS |
| --- | --- | --- | --- |
| Pull request | Must pass | Runs, blocks nothing | |
| Each week on main | Runs | Runs | Runs |
| Release branch, started by hand | Runs | Runs | Runs |
| Version tag, before the owner is asked to publish | Must pass | Must pass | Runs, blocks nothing |

### Only Linux holds a merge

All three did for one week in November 2026. The owner then reversed it. The other systems slowed
merges "a little bit" and "only really matter at release time". What makes this safe is that nobody
builds from main but us, on Linux. Someone who uses a published version gets one that passed
on Linux and Windows. If contributors begin to work on another system, or a project
begins to follow main, reconsider.

### May I merge while Windows is red or still running?

Yes. On 23 December 2026 the owner said to merge "without waiting for the platforms job from now on". Nobody builds from main
but us, on Linux, and a release waits for Windows. On 25 December they
said again not to wait, to watch the run, "and fix it in follow up if it fails". That it holds for a failure we know of before merging, and not only
for a run that has not ended, is our reading. If the
cause is in your change, repairing it first is usually less work, because the
branch is still open. Earlier the owner had twice asked to wait for Windows on a branch that
touched paths or processes. You can still choose that for such a branch.

After the merge, read the result once it is there. Nobody else will know as well
what the change did. Of 88 pull requests merged in December, six had failed on Windows or macOS. Small
branches repaired five. The code of the sixth was deleted. A failure does not stop other merges. On Windows it does stop the
next release. Repair the code or the test, and do not skip the test on that system without the reasons
in `design@knowledge-architect@platform-skips`. If you cannot repair it now, open an issue.

### Why Windows runs on each pull request and macOS does not

Windows fails now and then where Linux passes, often over line endings or the spelling of
paths. A weekly run would find that among a week of merges.

macOS ran there too until 24 December 2026. The owner found that GitHub "never has any runner
free for these recently". Among 231 macOS jobs, 31 never got a machine. Three tests have failed on macOS
alone since we began, the third at the tag of 0.13.0, which the owner published knowing it. That is too seldom to wait for, and it is not never, so the
release instructions start a run on the release branch, where a repair is still cheap. When the weekly
run fails, GitHub tells only the person who last edited its schedule, and it stops the schedule after 60 days without
activity (`grounding@knowledge-architect@workflow-triggers`). If failures
there become common, or someone develops on macOS, bring it back.

### The release checks the tag itself

`path@knowledge-architect@.github/workflows/release.yml` runs the gates on the three systems at the tag, and waits for Linux and Windows.
The run on the release branch cannot replace it, since it is started by hand and can be forgotten.
At 0.12.0 it took about half an hour, ten minutes of it waiting for a Mac.

### A release does not wait for macOS

It did until 0.13.0. On the release branch the macOS job was then cancelled after a quarter of an hour without
a machine, and the same could have happened after the tag. The owner proposed to stop requiring it if no run would start: "We can't get stuck on
releasing the project due to GitHub lack of runners." They have no means to provide a machine of their own, do not need macOS themselves and
have "no strong need" for these jobs, which they run mostly "for quality". A machine found that day would have said nothing about the day of the
tag, so we changed the workflow while one more attempt was waiting. The owner asked to keep the change even if that attempt worked.

So a version can appear that no Mac has tried. Tell the owner before they approve whether macOS passed, failed, is still waiting or
never got a machine. A real failure does not block either. That was our reading, and the owner had been told of it when they
asked to keep the change. They expect few, since macOS "has little reason to fail", and three
tests have failed there alone so far. What a particular failure should lead to was not discussed, so the
owner decides when one comes. For the one at the tag of 0.13.0 they decided to publish. If someone turns out to use the tools on macOS, or a machine becomes easy to have, reconsider.

### CI failed on something you did not touch

- Run the same gate locally on the same commit. If it fails there too, it is not the machine.
- Look at the date of the last green run. On 10 December 2026 every branch began to fail
  because a dependency had been withdrawn from crates.io. A new Cargo.lock repaired it. That test can no longer
  fail so, as `design@testing@new-project-built-by-a-test` explains.
- If the test passes when run again, it depends on timing. Say so in an issue, with the
  log. The next person will otherwise have the same doubt.

- `relies-on` `design@knowledge-architect@platforms-served`

## Why does a run fill the build cache each week? `subject:weekly-cache-fill-on-main`

A cache saved by one pull request cannot be read by another. Without a run on
main, each pull request begins by building every dependency.

### One run a week keeps main's caches alive

GitHub drops a cache nobody has read for seven days. The owner proposed a weekly run over one at
each merge, which would rebuild what is already there. The same workflow runs when
the pinned toolchain changes, and it is our only regular run on macOS. A pull request that changes
`Cargo.lock` saves a cache of its own for its later pushes.

The gain is smaller than we expected. The job a merge waits for took about five and a half minutes
before and after, though the suite also grew. Since the repository is public the
runs are free. A project that pays for minutes should measure first. See
`issue@gates@a-run-that-fills-a-build-cache-runs-every-test`.

### Caches that no run can read are deleted

The owner wants things to "run smoothly on their own", without leftovers. The clean-up ran at
first when a pull request closed, and never found the largest caches, because the slower jobs
saved them minutes later. In December 2026, 24 of them held 5 of the 10 GB GitHub
allows. `path@knowledge-architect@.github/workflows/cache-cleanup.yml` now runs at each push to main
and removes the caches of every closed pull request and deleted branch.
Without it GitHub would remove the least recently read ones when space runs out. We would lose little.

- `relies-on` `grounding@knowledge-architect@which-ci-runs-can-restore-a-build-cache`

## How do we avoid destroying work when we type Git commands? `subject:git-typed-by-hand`

`design@version-control@work-worth-protecting` says what our own commands protect. Most work
that was really lost went another way. An agent typed a Git command over edits it had forgotten,
or that belonged to someone else. We first counted five cases in three months, and the owner
reported more before that. Reports sorted later describe eight, two of which lost edits. We did not check which are the same.

### Look at what the command would discard

`git checkout`, `git restore` and `git reset` on a path, `git reset --hard`, `git clean` and `git rm -f` ask
nothing. Before one of them, run `git status` and `git diff HEAD` on the same path. A plain `git diff` is empty
once an edit is staged, and several of these commands discard staged edits.

| What you see | What to do |
| --- | --- |
| Nothing | Go on, except before `git clean`. It can delete ignored files that neither command shows. `git clean -n` with the same options lists them. |
| Your own draft, which you want to be rid of | Go on. Losing it is the point. |
| Work of your own that you had forgotten | Commit it first. |
| Something you did not write | Leave it and ask. Another session may be working there. |

Until December 2026 the rule was that no operation may ever lose content. It
forbade an agent to throw away its own draft. The owner asked whether losing it "was actually the point of the
command here", and proposed an exception for someone who first checks that nothing else goes with it. They had
narrowed an earlier version of the rule already because it forbade more than the danger it was made for. An earlier form of the
table also asked the agent to say each time that both diffs show only its own work. We dropped that, since looking is what
protects the work and a message each time adds noise.

A commit is the cheapest protection. If you are about to try something on a file, commit it
before, so that going back does not need a command that discards. The owner advised this after several
agents reverted an experiment together with their real edits. The stash is shared by all worktrees, so another
session can take what you put there. If the file already holds both, the Implementation method says to save the whole diff first and to undo the trial by hand.

A firmer rule is unlikely to help. When we sorted the retrospective reports of October to December 2026, a clear rule, often a
stricter one than this, had been in place in every such case but one. The exception was another project, which had no advice and lost
edits by restoring a file after a trial. Only this repository's guide had it. The
Implementation method now gives it, and the Recording method points there for edits of documentation. It still lets an agent discard its own draft.

### After a loss, look in the transcript first

`cargo klarch transcript show SESSION --tools --full` prints the edits of a session and the scripts it ran, so an agent's work can often be rebuilt from there.
In December 2026 the owner deleted a file by mistake that a session and its agents had built over several days, and recovered exactly that file by
reapplying the recorded writes, edits and commands (L34440 in the first row of `grounding@methodology@exchanges-with-the-owner`). Work done outside the session is not in it.
`design@worktree-pool@release-relinquishes-the-slot` counts on the same way back.

### Rewrite history from a clean tree

Then the result can be compared with the old head, and an edit that was there before cannot be mistaken for
damage. Commit what is open first. Some cases need no clean tree.

- An amend that adds what you staged, when nothing else is open.
- The `klarch history` commands that leave the files at HEAD as they are, such as `reword` and `split-by-path`, per `design@history@a-rewrite-that-keeps-head-s-files-needs-no-clean-tree`.

Afterwards compare. `git diff <old> HEAD` is empty when the base stayed the same. After a move to a new
base, `git range-diff` shows what changed in each commit. The comparison says nothing about documents that
existed only in the middle of the branch.

### A rebase that stops can damage the message

`git rebase --continue` deletes every line of the message that begins with `#`. We lost two
lines of a message that way, and no check notices. Finish the commit with
`git commit --cleanup=verbatim -C REBASE_HEAD` and continue after it. We measured the
alternatives in `grounding@version-control@rebase-behaviour`.

### A slot is a place to experiment

None of this applies inside a slot of the pool. It holds a copy, and its
release gives everything in it up, as `design@worktree-pool@release-relinquishes-the-slot`
says. An experiment can edit, commit and reset there. What a slot shares with everyone else is the branches,
the stash, the configuration and the remotes. Leave those alone, and move anything worth keeping to a branch
or a report.

- `relies-on` `design@version-control@work-worth-protecting`
