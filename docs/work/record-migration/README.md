# Recover the reasoning in the rest of our record

When this plan began our own record used `legacy-records`, and 294
design subjects in twelve components had no internal heading. The
`knowledge` component and the four below it were migrated in depth already.
This plan does the same for the rest before we release 0.13. The owner wants to
"smoke test seriously on real work inside this project" first, "which only makes
sense under the nominal case of an already migrated record".

Adding headings would pass the check and leave the old text in place. The
aim is that someone who changes a component can find out which problem a
choice answers, whether it still holds and how we know.

The questions below refer to the exchange with the owner of 23 December 2026.

## Why not trust the current text?

The owner warned that the rules of version 0.12 "had a tendency to promote
manufacturing arguments and relationships between design records" (Q1484). We then
found a rule that explains it, in the decision-recording skill at that tag.
When "no argument for it, no rival and no cost" stood behind a decision, "such as a
default approved in a batch", it said to "search for the arguments for and
against it, its costs and its rivals, and record what the search finds". Equal
rivals went to the owner as a tie. So a choice recorded as the owner's ranking
can be a real one.

The design of the twelve components says "rival" 213 times. The `knowledge`
components, already recovered, say it 6 times in about as many subjects. The number of
declared reliances tells less, 292 against 162.

| Source | What it can establish |
| --- | --- |
| The owner's own words, with the question they answered | What was wanted, and what stayed open |
| An incident, or a measurement with its conditions | That a problem is real, or was then |
| Code and tests today | What happens now. Not why. |
| A record, plan or commit message written by an agent under the old rules | A lead. Finding the same argument twice confirms nothing, since one agent may have copied another. |

- Start from the first three. Open the current record afterwards, to find
  what the search missed.
- Drop an argument nobody can support. Do not reword it. If a choice matters
  and nobody weighed it, say that.
- Take out every `relies-on` and add back those where a change to one text
  would make us reconsider the other.
- A decision can be sound with a bad argument beside it. Dropping the argument
  is no reason to change the code. If the choice itself looks wrong, bring it
  to the owner or open an issue.
- Do not attribute a new argument to earlier contributors.

### Tests can come from the old rules too

Version 0.12 defined work as a list of claims, "each with the test that could
refute it". The test had to be seen failing first, or to have a mutation on
record that it catches. That can produce a test for a claim nobody needed. The
owner suspects some of ours are like that, and asked us to judge the relevance
of those we meet.

- Which realistic mistake would this test expose, and who would notice it?
  Does another test expose it already?
- Take a test as evidence of a real problem only when something else supports
  it, such as an incident or a repair.
- Remove a test that pins an incidental detail, or a case nobody can reach.
  Say in the commit what it checked and why that does not matter. A test that
  only looks odd may guard an old defect, so look at why it was added first.
- A comment that lists exact source edits goes stale. Keep the reason the
  test exists, and drop the recipe unless someone will repeat it.

This concerns tests met on the way. It is no survey of all of them.

## How to do one part

1. An investigator recovers the history: what went wrong, what the owner
   asked, what was tried. Another follows today's behaviour through code, tests
   and use. Neither sees the other's report.
2. The main session compares the two with the current record, then writes. It
   groups by the questions a reader brings. It merges or drops subjects whose
   problem is gone.
3. A fresh reader checks what was lost, what is unsupported and whether a
   contributor finds the answers from the title alone. The reader gets the old
   text and the evidence, not our reasons.
4. Reports are saved under `material/` as they arrive.
5. [What we learned from doing it](process-notes.md) gets a note while the
   observation is fresh.

`work@engineering-knowledge` holds two documents on how the knowledge
components were recovered. Its migration-method.md describes the approach in
more detail and its migration-report.md says what misled us.
Follow the argument at a place that cites a changed subject. A citation can
resolve after the conclusion it supported has been reversed.

Include the grounding, issues, README files and code comments of a component
in its part. Correct a false statement when the evidence settles it.

## In which order?

| Part | Subjects | Note |
| --- | ---: | --- |
| Pilot, first stage: how do our Git tools avoid losing someone's work? | across three components | The owner reads the result before the second stage (Q1490). |
| Pilot, second stage: the rest of `git`, `history` and `worktree-pool` | 86 with the first stage | |
| The project root | 106 | Other components cite its reasoning. Its shared arguments were often repeated below. |
| `transcript` | 30 | |
| `gates`, `mutate`, `xtask` | 42 | |
| `create`, `cli`, `cargo-reader`, `testing` | 30 | |

Counts are those of `cargo klarch migration` when this plan was written. The
last migration also left ten root issues to reclassify. Section 7 of
material/migration/roots.md in `work@engineering-knowledge` lists them. Take
them with the root.

### Version control

`version-control` holds what the three Git tools need to know together (Q1488,
Q1489). What Git does goes in its grounding, not in its design. A problem
several tools face goes in its design. Move a measurement of Git out of a design
argument when someone else could use it, and cite it from there. `gates`, `cli` and
`check` hold a few too.

The root already answers part of the pilot's first question, in
`design@knowledge-architect@a-tool-s-writes-lose-nothing-the-project-wrote`. It covers
every tool that writes in a project, and its principle stays there. The parent explains
what is particular to Git, such as commits no ref reaches. Do not write a second
account.

Two commands of `history` are still to be written, in
`work@history-commands`. The owner will give them to a fresh session as
the first test on real work (Q1487). Recover what exists, and leave
the design of those two commands alone, so that the test starts from nothing
already solved.

## The branch

The move under `version-control` and this plan merge first. The long-lived branch
starts after that.

- **`legacy-records` is off from the first commit** (Q1486). `check` then fails
  until the end and lists the 294 subjects without an internal heading. It goes on
  to judge everything else, and `show` and `generate` work. That needed a change
  to the checker first (Q1491). The owner sees it as right in the long
  term too, since a missing heading "is far from a significant structural issue".
- **At the merge the branch becomes one commit per part** (Q1492), so that each
  can be read on its own. The proposal was to skip the `commits` check while working and run it on the final
  commits. We ran it on the last one alone, so main holds about 40 commits of pull request 187 of which those in the middle fail `check`.
  We told the owner before the merge, but wrongly as something they had accepted in Q1492. For consumer projects the owner recommends ignoring that check
  on the branch and squashing. In the owner's words, quality of documentation and
  readability of commits "takes priority regarding any kind of rigid rule that we
  have", and a rule that prevents it should be questioned.
- Keep other work on main small meanwhile.
- A squash erases what was added and deleted inside the branch. Keep this plan
  and its reports in the tree at the merge, and retire them later.
- A squashed migration was tried without the mode, and `commits` passed as it does with it. See
  the [study](material/parts/legacy-removal.md).
- Keep the commit that takes the key `legacy-records` out of our manifest separate and first. The program can no longer read a
  tree that has the key, so the message of any other commit on top of it could not cite what that commit retires.

## What comes after?

1. Merge the migration branch, done on 24 December 2026 as pull request 187. "Current branch is already very large", the owner wrote, and smaller ones would be safer once it had merged.
2. The six improvements below, each on a branch of its own.
3. Assess the methodology we ship against our goals, as an adopting project receives it. The owner asked for this before the release: "We
   have designed all of it without taking a proper look over the complete result". See the section on it below.
4. Release 0.13, published on 24 December 2026 with the approval of the owner. They accept limited trials of how agents behave.
   "fine tune the instructions over the next version", they wrote. One test failed on macOS at the tag, because it named a signal by its number, which `kill` refuses
   there. Whether `mutate` puts the file back after Ctrl-C on macOS is untested until that job runs again.
5. Migrate thaum on the same scale, the first project to follow the new upgrade notes. The owner asked the session that carried this
   migration to orchestrate that one too, because of what it learned here. A fresh session in thaum would start with the
   old instructions in its context. Agents launched from here receive our AGENTS.md, so each brief has to send them to thaum's own goals and rules.
   It began on 24 December 2026 on the branch `migrate-0.13` of thaum, which holds its own plan. The owner agreed to this order.
   1. Its goals, principles and operating assumptions, with the owner. Every later step is judged against them. Start from what the owner said. They stay open, and needs found
      during the conversion go back to the owner.
   2. Its own instructions and extensions, beyond what we used to ship, by the Author method. The owner wants to take part. Settle those that
      converting agents will receive before the large conversion starts.
   3. The design records. Read the comments of the code each one covers, since they can hold reasons that the record lacks.
   4. The comments in its code, for most of them. The owner expects this to be "quite a bit harder". Try one component first and show the owner what was kept, rewritten and removed.
6. Take the remaining items of `work@engineering-knowledge`, and the test on the two history commands (Q1487), which the owner starts
   when they are available. Neither holds the release.
7. Go through our own record and comments for statements that teach nothing, by the question of Q1543. The owner agreed to
   do it after the thaum migration (Q1545), which will show whether agents remove too much or too little.

`legacy-records` is removed (Q1480). A project can therefore no longer pass `check` with half of its record converted, which we told the
owner after they had agreed.

### What must reach migrating projects before the release

The owner requires that the lessons on manufactured records and tests reach
migrating projects properly at the release, with the reason they exist.
A project that converts its files without them
keeps the invented arguments and gives them a current look.

| Where | What it does |
| --- | --- |
| The changelog of `cli`, step 1 of the upgrade | Says what the old rules asked for, what that produced and how to judge a record or a test |
| The same, steps 3 to 7 | A branch for the whole migration, `commits` ignored on it, one commit at the end, and old rejected designs and tripwires read before they go |
| The handbook page on recovering knowledge | Teaches the technique to someone who meets old records later, with one invented reason from our own record |

A [cold reader](material/review/upgrade-trial.md) followed the notes on a copy of a real 0.12 project. The order held and six gaps are repaired. The
question on five old entries was what they would do with each. Reading the lesson first changed three of their answers.

## Progress

The crates have moved under `version-control`, and the two pages on Git's
documentation are one. A [general reader](material/review/setup-general.md)
and a [transcript reader](material/review/setup-transcript.md) examined that and
this plan. Both found what Q1491 describes. They also corrected counts, the account
of the old rule and a test that could still pass with nothing read.

A missing heading now fails `check` without hiding anything else (Q1491). A
[reader](material/review/missing-headings.md) found that old rejected and tripwire
entries still do, and that tests had stopped covering registers other than design.

Three defects the investigators met in the Git tools were repaired first. A
[correctness reader](material/review/git-tool-defects.md) found that the first
repair locked a slot out of its own pool, and that one message told an agent to change
another agent's checkout.

The owner made a principle of putting quality before a rigid rule, as
`principle@rules-serve-quality`. A [foundations reader](material/review/rules-principle.md)
found that its first account of 0.12 claimed more than we had shown.

The branch exists and `legacy-records` is off on it.

Two investigators prepared the first stage of the pilot. One recovered
[how the protections came about](material/version-control/loss-history.md), and the
other tried [what the tools do today](material/version-control/loss-today.md).
Neither saw the other's report. The scripts and logs that the second one names were
not kept, apart from two that test Git and now sit with its grounding. It read
the tools before the three repairs above.

The first stage is written. A [record reader](material/review/keeping-work-record.md)
found a quotation that had lost its condition, a guide that now said two opposite things
and ways to lose work that the page did not list. A
[code reader](material/review/keeping-work-code.md) found that the printed clean-up
command could not run here, which the record reader had seen too, and two properties
that no test covered any more. The answer to its
question is `design@version-control@work-worth-protecting`. It is applied in
eight others. The nine replace 18 older ones.

| Component | Subject |
| --- | --- |
| `history` | `design@history@old-head-kept`, `design@history@a-tree-changing-rewrite-needs-a-clean-tree-and-brings-it-to-the-new-tip` |
| `git` | `design@git@ref-writes-never-overwrite-another-writer`, `design@git@worktree-brought-to-the-new-tip-after-the-branch-moves` |
| `worktree-pool` | `design@worktree-pool@release-relinquishes-the-slot`, `design@worktree-pool@no-timeout-frees-a-lease`, `design@worktree-pool@take-deletes-no-scratch`, `design@worktree-pool@slot-pruning` |

What Git does is now in `grounding-area@version-control@files-and-index` and
`grounding-area@version-control@refs-and-collection`. The code follows Q1494 and
Q1495. The root's rule that nothing may ever be lost is gone too, replaced by
`design@knowledge-architect@git-typed-by-hand`. The root also said that only the owner can authorise pruning. An agent had derived that, and the owner never
asked for it. An agent may now prune free slots after looking (Q1512).

The 156 backups from before the change were deleted with the owner's agreement
(Q1497). The owner agreed to wait before letting a rewrite drop old
backups itself (Q1498), to see first whether cleaning up by hand is enough.

The owner read the first stage, called the page on keeping work "pretty good" and asked
to continue the same way (Q1490).

### The second stage

It covers the rest of the three components, in two halves. One is the worktree
pool. The other is the Git library with the history commands. Each half has two
investigators who do not see each other's report, one for the history and one
for today's behaviour.

| Half | Its history | What it does today |
| --- | --- | --- |
| The pool | [report](material/version-control/pool-history.md) | [report](material/version-control/pool-today.md) |
| The Git library and the history commands | [report](material/version-control/rewriting-history.md) | [report](material/version-control/rewriting-today.md) |

The script `rewriting-facts.sh` that the last report names is now with the grounding, in
crates/version-control/docs/grounding/material/.

The reports raised four questions. The owner agreed to all four proposals.

| Question | What we found | What the owner agreed to |
| --- | --- | --- |
| Q1500, keep working beside a pool of 0.12? | Nobody met a collision. The code for it caused one Windows failure and fills large parts of three subjects. | Drop it. The changelog says how to clear old slots first. |
| Q1501, keep printing a job count for each agent? | The owner agreed on 19 December to drop it and to build slots one after the other before starting the agents. That was for a tool since removed. | Drop the count and teach the preparation. |
| Q1502, keep the kind of a slot? | 28 of 837 agents used one here. That was misleading, see Q1524. | Drop it. |
| Q1503, which Git do we need? | Several floors from 2.30 to 2.40, one for each option. | 2.43 everywhere, the version of Ubuntu 24.04. |

The 20 old slots of this clone were removed with the owner's agreement (Q1504), which freed 164 GB. The old
scratch directories stay in .git/klarch/scratch/ until the migration ends. They hold about 840 reports that the
remaining parts may need as evidence.

The report on the pool today reproduced four defects, which are repaired. A slot released in the middle of a merge
or a rebase is never taken again. One take at a commit that tracks `target/` makes every free slot
unusable. A sparse clone gets no new slot. `prune` loses track of a slot it cannot delete.

The report on rewriting reproduced two more, repaired too. A rebase across a renamed file was refused
although `git rebase` does it, because we compared patch ids. That comparison is gone. A
fixup could not repair a file that the generator failed to read.

The record of both halves is written. The three components and their parent had 90 design
subjects before this branch and have 40 now, in less than half the words. What Git does is in 19 findings.

| Where to start | What it answers |
| --- | --- |
| `register@version-control@design` | Which work we protect, which Git we need, and why these tools do without the checker |
| `register@version-control@grounding` | What Git does, with two scripts that try it again |
| `register@git@design` | How our tools ask Git, change history and handle worktrees |
| `register@history@design` | What the rewriting commands are for and what they promise |
| `register@worktree-pool@design` | How slots, scratch and feature worktrees work |

Two issues came out of it. `issue@worktree-pool@agents-that-must-commit-have-no-place-in-the-pool`
is open. The other, that the plan of a reword showed only first lines, is settled in
`design@history@report-before-apply`. What it left is
`issue@history@a-reword-applied-at-once-has-its-plan-unread`.

Three readers examined this half, and the code changed with it.

- The [record reader](material/review/pilot-record.md) found the owner's argument about memory
  missing, although they had asked for it to be recorded. Two issues had been closed too early, and several
  passages elsewhere cited a subject for something it no longer said. Citations had been redirected by a script.
- The [code reader](material/review/pilot-code.md) found two defects in our change to `take`. A slot could
  lack files of its commit, and a take could add an edit to the stash of every session. It also found an older one. A
  rewrite went ahead where Git reports a conflict without naming a file.
- A [general reader](material/review/pilot-guidance.md) followed the upgrade steps with 0.12. The ones for
  someone who has already upgraded did not work.

After the repair, about 900 random branches were rewritten by our commands and by `git rebase`. Where
ours went ahead, the result was the same. Among 164 refused moves onto a new base, `git rebase` would have managed 2. In both, a
commit had become empty, which we refuse on purpose.

All of that is repaired. A submodule in a slot and the two types for a commit became issues. `principle@git-is-reached-through-the-shared-library`
is new, because the owner had asked for one. It still needs a foundations reader, best together with
the principles of the root.

`design@version-control@git-tools-stand-alone` says that nobody weighed it as a lasting rule. The subjects on
components at the root still argue from it as if someone had. Reconsider them with the root part.

### The root

Its subjects are divided by the question a reader brings. Each stage has the same two
investigators as before.

| Stage | Question | Where the old text is |
| --- | --- | --- |
| 1 | How does work get from a branch to main, and to a release? | `design-area@knowledge-architect@reaching-main`, `design-area@knowledge-architect@versions-and-releases` |
| 2 | How is the code divided, and what may users rely on? | `design-area@knowledge-architect@components`, `design-area@knowledge-architect@naming-and-packaging` |
| 3 | How does the workspace build, and what do our tools share? | the three other areas, recovered in part already |

Stage 1 is written, from the reports on [its history](material/root/main-history.md) and [what happens
today](material/root/main-today.md). Its 39 subjects are 14 now, in half the words, and
five findings on GitHub and crates.io moved from arguments to the grounding.

| Where to start | What it answers |
| --- | --- |
| `design-area@knowledge-architect@reaching-main` | What GitHub enforces, what a merge does to commits, what to wait for, and how not to destroy work with Git |
| `design-area@knowledge-architect@versions-and-releases` | What a version number and a changelog tell, and how a release goes out |

Changes that came with it:

- Caches of closed pull requests are deleted at the next push to main. Before, the clean-up ran too early and missed 24.
- A test compares the crates that release.yml publishes, and their order, with the workspace. It replaces copies of whole
  workflows that passed with a crate missing. release.yml reads the versions it checks from the workspace.
- The wait for CI has an end, and a cancelled run no longer counts as passed.
- An agent may discard its own draft after looking at it. The owner had proposed that exception on 30 November, and it
  had waited in an issue.
- release.md no longer asks to edit a section that README.md lacks.

Four issues closed with it.

| Issue | Why |
| --- | --- |
| The publish order is spelled by hand | A test now compares it with the workspace. |
| A session cannot discard its own draft | It can, after looking. We decided it from the owner's proposal, and they agreed (Q1536). |
| The workflow tests drop text that CI runs | Those tests are gone. An escaped job name or an invisible space could still pass the new ones. Nobody would write either by accident. |
| The Git section of the guide repeats its designs | It is a third shorter and gives the steps, with the reasons left to one page. |

Three readers examined this stage.

- The [record reader](material/review/root1-record.md) found the policy of crates.io shortened into a misreading that the owner had
  corrected before, a sentence of theirs stretched to cover a known failure, and a wrong fact about another project.
- The [code reader](material/review/root1-code.md) found that the wait for CI called a cancelled run a success, and that the new
  tests let through a condition that skips the check.
- The [instructions reader](material/review/root1-instructions.md) lost staged work by following our advice to look first. A plain
  `git diff` does not show it. The record reader found the same.

All of that is repaired.

Left for later:

- `issue@knowledge-architect@retired-crates-remain-on-crates-io`, which waits for the owner
- Three tests of the checker that today's report doubts, in its section 5. Judge them when we reach `check`.

Stage 2 has its reports too, on [the history of the crates](material/root/crates-history.md) and [the crates
today](material/root/crates-today.md). The owner answered its questions on 24 December.

| Question | Answer |
| --- | --- |
| Q1506, merge `create` into `cli` before 0.13? | Yes. The other splits seem justified enough. Whether `model` and `check` should be two remains in doubt, and they stay two for now. |
| Q1507, stop promising the Rust structs that hold a command's arguments? | Yes, the promise had become "too harsh of a requirement". |
| Q1508, what about a published crate we retire? | Leave it, since it cannot be removed. Keep the knowledge that it existed and was ours. |

The owner also read the two new principles. "The principles are right I think", they wrote.

Stage 2 is written. Its 42 subjects are 17 now, in a third of the words. What Rust and Cargo do is in
`grounding-area@knowledge-architect@rust-and-cargo`.

| Where to start | What it answers |
| --- | --- |
| `design-area@knowledge-architect@components` | When to make a crate, where a new tool goes, and what our commands share |
| `design-area@knowledge-architect@naming-and-packaging` | What we promise to users, and how it can grow |

What changed with it:

- Contradicting options are refused by the parse alone. About 300 lines that protected hand-built values are gone.
- `cargo x` no longer links all of `klarch` for one constant.
- `gates` and `mutate` keep their public part small in the same way as the other crates.
- Five issues closed. One asked whether subjects argue from a criterion we have dropped, and those are gone. One held leads that
  other subjects have answered since. One listed reliances that were not declared, and the rewritten subjects declare them. Q1507 made
  a fourth unnecessary, and the fifth is fixed.

A [record reader](material/review/root2-record.md) examined it. The new page on output would have led someone to stop `mutate` before it
restores a file. It gave the owner a condition they never set, and cut a sentence of theirs that qualifies the one we quoted.
A [code reader](material/review/root2-code.md) compared 5,390 command lines before and after. One was accepted that had been refused. The cause
is a rule of clap we did not know, and it had been hiding a defect of `history reword` since 0.12.

`create` is merged. Its design is `design-area@cli@creating-projects`, still to migrate with the rest of `cli`.

The owner asked for two more things on 24 December. What agents do with a rigid rule is now
`principle@teach-methods-before-rules`, and the methods no longer discourage launching agents. The
owner read the new text of AGENTS.md and called it exactly what they had in mind (Q1505).

A [foundations reader](material/review/two-principles.md) examined that principle and the one on Git. The first could have been
read as permission to skip a mandatory review, and its test for when to write a rule was presented as
the owner's. The second claimed a repair that `mutate` has only in part. Both are corrected. The owner has since read both
and agrees.

### All remaining parts at once

On 24 December the owner had quota that expired the next morning and asked to use it to finish the migration, if possible with
the release on the same day. The next large use would be the migration of a consumer project. They do not have time
for the smoke tests planned above. They added "Do not take that as a reason not to report to me for significant changes and ask questions". They accept a release with "limited testing of behaviour of agents", and expect
tests in consumer projects, with real engineering tasks, to tell more.

Twenty investigators started together, two for each remaining area, one on removing `legacy-records` and one
on what else the release needs. One writer for each area follows, in a worktree of its own, then fresh readers.

The owner answered seven questions on the same day, with "Yes to all".

| Question | Answer |
| --- | --- |
| Q1480, remove `legacy-records` before the release? | Yes. No release had it, and an upgrade from 0.12 ends in the same tree without it. We corrected the cost afterwards, and they confirmed it. |
| Q1509, give the owner's quota as the reason to ask above about ten agents? | Yes |
| Q1510, docs/work in 0.13, with `work@<id>` and `register@work`? | Yes, so that adopters move their documents once |
| Q1511, make `locate_typed`, `history` and `history_without_manifest` internal? | Yes. `Embedding::dispatch` replaces them. |
| Q1512, may an agent run `worktree prune`? | It may remove free slots after looking, and asks before deleting another session's scratch directory. |
| Q1513, stop asking to report every new kind of metadata line? | Yes. Ask only where a line could hold a message or its author is unknown, and count the rest. |
| Q1514, drop `init --command`? | Yes |

Later the same day they answered these.

| Question | Answer |
| --- | --- |
| Q1515, stop refusing a pipe in `cargo x gates`? | "yes it was not the right approach" |
| Q1516, remove the option `--ci` of the gates? | "You can delete the ci flag for now since it has barely any purpose right now". They will bring it back in another shape, see `issue@gates@rework-how-the-gates-are-started`. |
| Q1517, what did killed mutation runs cost? | The loss came from elsewhere. "what was losing work was agents trying out mutations manually and hard resetting or using checkout -f to revert, while much more than the mutation was sitting in the file. Mutate was meant to cover for these cases mostly, and overall facilitate the process of mutation testing." |
| Q1518, list the titles of the goals in AGENTS.md? | "yes I think that'd be good" |
| Q1519, keep a setup route for projects without Rust? | "remove it" |
| Q1520, refuse a build of another checkout only for commands that judge the project? | Yes |
| Q1521, suggest that projects compare optimisation levels now and then? | Yes |
| Q1522, run most `klarch` tests inside the test process? | "agreed", as a direction to carry out after the release |
| Q1523, refuse a `redact.toml` with an unknown key? | "agreed" |

They also asked to add, before the release, how participation of the owner and autonomy of agents are linked. "the autonomy of agents
is not really supposed to exist from scratch, it is something that builds up over time and accumulation of knowledge". The instructions
for recording "have to explain this intent". It is in two goals, in `design@methodology@autonomy-builds-on-recorded-answers`, and in
the recording and design methods. The owner read the added sentence of the goal on participation and agreed to the changes. They confirmed the one on familiarity later (Q1535).

Then they warned about removals. "past use is not always indicative of future use". It is "far from sufficient to conclude removal is the right
solution". That is `principle@non-use-is-not-uselessness`. An [investigator](material/review/removals.md) went back over what this branch removed for
lack of use. One removal went back to the owner, that of slot kinds (Q1524). They agreed to leave kinds out of 0.13 and to open
`issue@worktree-pool@a-full-build-may-get-a-slot-with-a-small-one`. The others stand. A [reader of the
goals and principles](material/review/foundations.md) then found several statements that no longer agreed, now repaired.

### The comparison with the owner that we had missed

Transcript review is mandatory once choices are settled with the owner. From 23 December, 18:46, until after the merge of pull request 187, nobody did one
and the owner was not told. The method asks for it as a discussion concludes, and a session that goes on for days never seems to. Two readers then
compared the [first half](material/review/exchange-first-half.md) and the [second half](material/review/exchange-second-half.md) of what had been left out. The record followed the
exchange closely. The repairs concern Q1492, Q1480, Q1502 with Q1524, a quotation that was not the owner's, and two remarks
cut too short. Three points went back to the owner, who agreed to all of them. `legacy-records` stays out of 0.13 at its real cost (Q1480). The sentence on familiarity
in `goal@owner-participation-in-design` is right as a goal (Q1535). An agent may discard its own draft after looking, without telling them each time (Q1536).

### Six more improvements before the release

The owner had quota left and proposed to "bundle a few more improvements in the release". They agreed to all six we offered (Q1525), each on a branch of its own after this one has merged.

| | Contribution | Issue it answers |
| --- | --- | --- |
| A | Search within one session, and open one without reading the whole project | Done. Both issues are closed. See `design@transcript@transcript-query-verbs` and `design@transcript@one-file-in-memory`. |
| B | Prune slots and keep the reports, and name what still runs in a slot at its release | Done, and both issues closed. See `design@worktree-pool@slot-pruning` and `design@worktree-pool@release-names-what-still-runs`. A [reader of the code](material/review/pool-prune.md) found that `prune` did not look for programs, now repaired. |
| C | `check` reports a gates or mutation library of another version than the checker | Done, see `design@check@library-versions-compared`. A [reader](material/review/library-versions.md) found a lock file that Cargo ignores, and proposed the smaller form we kept. |
| D | The gates remove the variables by which Git names a repository, `GIT_INDEX_FILE` included (Q1527). A gate that needs it can set it for itself. | Done. `design@gates@gates-scrub-rustc-bootstrap`. A [code reader](material/review/gates-git-variables.md) found no blocking defect and four small gaps, now repaired. |
| E | One rule for exit codes (Q1526). A search gives 0 if it found something and 1 if not. Listing a whole collection, or having nothing to do, gives 0. A [reader](material/review/exit-codes.md) found that an unreadable register passed for an empty one. | Done, with the remaining cases (Q1539). See `design@cli@exit-code-ladder`. |
| F | Tell adopting projects that quality comes before a rigid rule | An issue of `methodology` on teaching that rules serve quality, now closed. AGENTS.md and the Author method say it. |

A [reader of instructions](material/review/rules-for-adopters.md) examined F. Our own example gave an agent a motive that nobody knew, and
a mandatory field with nothing to say had no way out.

### Does the methodology we ship serve our goals?

The question is whether an owner who adopts 0.13 gets what our goals promise, and what stands in the way.

| Question | Answer of the owner on 24 December 2026 |
| --- | --- |
| Q1528, where do you suspect we fall short? | Quoted below |
| Q1529, judge it for your own projects first, and only note where an outsider would struggle? | "yes my projects first" |
| Q1530, hold the release only for instructions that mislead or work against a goal? | "agreed". The rest becomes issues for the next version. |

The owner feared most for independent examination at the proper moments and for recording what they say. They think we
"consolidated these two quite a bit". They suspect that we might still fall short on two aspects of design, which they call "really critical".

- "agents questioning my words and premises of proposed solutions"
- "agents involving me in design discussions while bringing sufficiently detailed explanations of proposals, flagging alternatives when relevant,
  and weighting costs, while accounting for goals and assumptions"

They added: "I think we removed quite a bit of weight on proposing alternatives, for good reasons overall because this tended to manufacture them, but
proposing alternatives is still fairly important to design, and showing them to me is important for my involvement."

Five readers started from different places. [Their findings](material/review/assessment-findings.md) are on one page. Two compare the text with the goals, one of them on the goals about owners and agents only. One reads
everything in the order a new session meets it. Two look at real sessions, on design discussions and on review and recording. Agents that a session of Claude Code launches
receive the owner's messages, so all five know these suspicions, and their agreement with them proves less. Whether to
try the handbook against no handbook is decided with the owner once these five are compared.

The two who read all of the text or most of it found that it holds together. Three of the five found that it hardly said what to show the owner. The owner then named the 0.12 design skill as the best part
of the old workflow for that. So its exchange is back in the Design method, `design@methodology@structure-the-flow` says why, and
`issue@methodology@does-the-design-exchange-work` keeps the trial that only the owner can do. A [reader of the instructions](material/review/design-exchange-instructions.md) found that
an agent could still take silence on one of several choices for agreement. A [reader of the record](material/review/design-exchange-record.md)
found that we had left out what spoke against our account. The method grew by several hundred words, although we had told the owner it should not. What could be cut instead
is in `issue@methodology@passages-that-say-the-same-thing-twice`.

| Question | Answer of the owner |
| --- | --- |
| Q1531, what must an agent show before asking for a choice that matters? | No direct answer to the wording. They pointed to the 0.12 design skill, and "The cost of longer messages is needed for better involvement". |
| Q1532, when is the comparison with the exchange due? | "agreed, before a merge" |
| Q1533, did the named threads and summary tables of 0.12 help? | The numbered questions are better, "especially for iterative design". The old structure was "noisy and too much rigid". |
| Q1534, does the new section describe the design partner they want? | "yes that looks right overall. I'll judge the details later on" |

Later that day the owner added that alternatives in the old discussions were "nonetheless useful", even when a bit forced, and that "our record rules clearly manufactured them". The method had
warned against weak alternatives more than it asked for good ones, and now asks for real effort.

The assessment also found that Contribute contradicted itself for a project whose `base` is `origin/main`. The procedure now covers it. A
[reader](material/review/shared-main.md) followed it in two projects while someone else integrated, and nothing was lost. The first version no
longer said which branch it called main.

A [transcript reader](material/review/exchange-today.md) compared all this with the owner's words before the merge, under the new rule. It found a repair that we had
promised and forgotten, a sentence that small tasks may use the methods lightly.

The owner then asked whether reviews went to specialists or to one reader. They were often given to one, and the fitness and architecture roles had read no finished
work. Each question now gets its own reviewer, and one general reader is kept for very small changes (Q1538). `design@methodology@review-axes` says why. [Five readers](material/review/one-reader-per-question.md) examined the change
under its own rule.

### Which older problems should be solved before the release?

The owner asked for "a quick pass over older known issues, for defects that would be better solved before a release, or that would be very quick fixes
on their own". Four readers went through about 200 open issues. None had to hold the release, and 23 are closed.
Their reports are beside this plan, on [checks](material/review/older-issues/defects-check.md), [tools](material/review/older-issues/defects-tools.md),
[other issues of the tools](material/review/older-issues/others-tools.md) and [methods](material/review/older-issues/others-methods.md). Ten issues they called quick stay
open, some with a repair already tried.
[Six readers](material/review/release-repairs.md) examined the repairs.

| Question | Answer of the owner |
| --- | --- |
| Q1539, should the remaining exit codes follow the rule before users check their scripts for 0.13? | Yes, for the four cases put to them, with `transcript list` kept at 1. `history reword` keeps 1 too, which they agreed to later. |
| Q1540, can the issue on surveying prior art close? | "I think my plans for that got covered in the refactor mostly." They were "a destination for results, which is now docs/grounding, and more methodology about it, which is covered". |
| Their proposal to drop the date column of `issues` | "it serves nothing and takes up context". Done. |
| Q1541, may a patch skip the number of a release that announced nothing? | Yes |
| Q1542, does the old issue on fixed merge procedures belong with the rework of the gates? | Yes. Whether every project must use our gates library is a question there. |

### What should an agent do with a statement that is out of date?

The owner raised this before the release. Agents tend to update stale statements that are of no use to anyone. Our first proposal was a table of what to do with
each kind of statement, and they answered that it "should not lead to drop useful things". [Three readers](material/review/useful-statements.md) examined the text. `design@knowledge@preserving-understanding` has the reasoning.

| Question | Answer of the owner |
| --- | --- |
| Q1543, is it one question, for new and old statements alike, of what this teaches someone who can already read the project as it is today? Does "higher knowledge" mean what a reader would understand or notice, and not that anything the code shows is useless? | "yes that's how I meant it" |
| Q1544, does the release wait for it? | "yes it should wait for this, this is fairly critical for the migration of thaum imo" |
| Their remark while we wrote it | "derived from reading" was "a severely wrong criteria". The question now asks what a reader could miss, since the agreed wording could be taken for that criterion. |
