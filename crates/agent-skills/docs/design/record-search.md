# Agent skills design: The record search

## The record search

### One installed agent grades every kind of entry that `klarch worklist` gives one agent directory, and fills the report `klarch worklist --verify` judges `##one-record-searcher`

`agent@knowledge-architect-record-searcher` takes the path of `work.txt` and one agent directory that
`klarch worklist --out` wrote, per `design@query@worklist-writes-and-verifies-the-reports`. It reads
every file of the work whole, then its entries whole, an issue up to its `## Supplement`, per
`design@agent-skills@an-issue-supplement-holds-what-no-verdict-needs`, leaning to recall, with their context entries
and its goal title lines, edits its report in place and runs `klarch worklist --check` on it,
repairing each finding, before it returns, per `design@query@worklist-check-judges-one-report`, or returns it as text where the harness refuses every
write of it. The same agent grades the clusters of a cluster agent and the goals of a goal agent,
per `design@query@goal-context-once`.

One agent grades every kind of entry, since a cluster holds a head beside the `rejected` entries it
cites and the issues and tripwires that cite it, per `design@query@cluster-rooted-at-a-subject`: an
agent per kind would read half of every cluster. The search runs in subagents, a dispatch fixed on a
property of its step, an output whose form a command checks, per
`design@agent-skills@dispatch-fixed-only-on-a-step-property`: the session acts on the checked
reports, and the reading of the record is the agents'.

**Relies on:**

- `design@query@cluster-rooted-at-a-subject`
- `design@agent-skills@dispatch-fixed-only-on-a-step-property`

### An issue entry may end with a `## Supplement` holding what no verdict of the record search needs `##an-issue-supplement-holds-what-no-verdict-needs`

An issue entry's optional last level-two section, `## Supplement`, holds what someone fixing the
issue needs and someone judging whether a piece of work closes, touches, worsens or depends on it,
or meets its trigger, does not: reproduction steps, a series of figures, a list of instances, logs,
the detail of what was ruled out. `## Details` alone states the claim, why it matters and what would
close it; a trigger, a re-entry point and the owner's words kept verbatim stay there, since a
searcher given the entry up to its supplement judges `trigger-met` against the first two, per
`design@agent-skills@verdict-report`, and the third is input to the discussion that judges the
entry. The searcher is given the entry up
to the section, per `design@query@searcher-given-an-issue-up-to-its-supplement`, and reads the rest
with `show` where a verdict would rest on it. `skill@knowledge-architect-issue-tracking@issue-entry`
states the test where an entry is written or edited, and
`skill@knowledge-architect-issue-tracking@read-before-diagnosing` names `show --without-supplement`
for the scan of the candidate entries; `skill@knowledge-architect-design@discussion-loop` names it
where the grounding reads an issue.

`skill@knowledge-architect-issue-tracking@cold-reader-standard` makes an issue entry long on purpose,
and each searcher reads the entries it is given under a bound in words, per
`design@agent-skills@one-record-searcher` and `design@query@worklist-bound-is-40000-words`: a
reproduction no verdict needs costs every search that selects the entry, in agents or in the room
left for other entries. Most of the words of this repository's open issue entries sit outside
`## Summary`, `### Why it matters`, `### What would close it` and `### Trigger`, as the command in
the message of the commit "[review] Repairs of the review before the merge of the issue
supplement, and its record" measures; a share that fell to a small part of those words would leave
the section little to save, and reopen this decision. The rivals:

- **No section, the word bound packing the issues as they are**: the share above is a cost every
  search pays.

- **The search reads only the fields every entry owes beside `### What`**: `### What` states the
  claim and its mechanism, which `touches` and `worsens` judge against, and nothing checks what
  `## Summary` holds.
- **The supplement in a second file beside the entry**: one file per entry, per
  `design@check@a-file-register-is-a-directory-of-entries`.
- **A checked bound in words on `## Summary` and `## Details`**: no measurement gives a threshold,
  and what an entry holds is already the instructions' to state, as every rule on how the record is
  written is.

The test applies when an entry is written or edited, so an entry written before it conforms as it
stands. The one migration is that of an issue entry already holding a level-two `## Supplement`
followed by a heading of level two or one, which the check reports, per
`design@check@a-file-register-is-a-directory-of-entries`.

**Relies on:**

- `design@agent-skills@one-record-searcher`

### A report that fails `klarch worklist --verify` goes back to its searcher, at most twice, and its dispatcher never repairs it `##failing-report-goes-back-to-its-searcher`

A report of `agent@knowledge-architect-record-searcher` that fails `klarch worklist --verify` goes
back to its agent and is never repaired by the dispatcher, since choosing a verdict or an action routes an act, which
is the grading `design@agent-skills@one-record-searcher` gives the searcher. It goes back with the
check's lines that name it, verbatim, through a run of the search's workflow on the failing agents
alone, per `design@agent-skills@search-runs-a-saved-workflow`. A report that fails a third time
fails the search, which the session reports with the check's output, and so does a check that stops
on anything but a report.

A bound is owed, since a searcher can repeat a finding, and a loop with none would never end. Two
sendings back over any other bound, none weighed and none grounded by a measurement, which no goal
ranks: the session's ranking.

**Relies on:**

- `design@agent-skills@one-record-searcher`

### The record search's searchers run in one saved workflow of one step, which the session runs on the agent directories `klarch worklist --out` wrote `##search-runs-a-saved-workflow`

The installed text ships the saved workflow `knowledge-architect-record-search`, per
`design@agent-skills@search-workflow-ships-installed`. Its one step dispatches, in parallel, one
`agent@knowledge-architect-record-searcher` per agent directory its `args` name, each given that
directory as its scratch directory and, on a run after a failing check, the check's lines on its
report, per `design@agent-skills@failing-report-goes-back-to-its-searcher`. It returns, per agent,
whether the searcher wrote its report or its report as text, and each agent that returned nothing.
The harness runs it by the name its `meta` declares, per
`design@agent-skills@saved-workflow-name-is-its-file-stem`. Every other step of the search is the
session's: the commands, per `design@agent-skills@the-session-runs-the-worklist-commands`, and the
seed review, per `design@agent-skills@seed-review`.

The standing argument:

- **The searchers return to the session once, together.** The search runs in agents, per
  `design@agent-skills@dispatch-fixed-only-on-a-step-property`, and the searchers are most of its
  cost, as the commit "[agent-skills, query, cli] The record search is run by the session, with one seed reviewer and a workflow of one step" measures with the script its message keeps. A searcher the
  session dispatches by hand returns to it on its own, and each return is a turn that reads the
  session's context again, so the nearest rival, no workflow, adds a turn of the session per agent
  directory: 394 turns over the 37 searches of that commit's corpus that dispatched a searcher,
  from 3 to 25 in one search, which the script it keeps counts again.
- **The searchers' prompt has one home, the script's function `briefs`**, which a test of the
  installed text runs, and which a session that cannot run the workflow reads, per
  `design@agent-skills@fallback-dispatch-line`. The script keeps no other step, so no other step has
  a second home there.

**Relies on:**

- `design@agent-skills@search-workflow-ships-installed`
- `design@agent-skills@dispatch-fixed-only-on-a-step-property`

### The steps of the record search that every occasion shares are one fragment, hosted by the skill of each occasion, which keeps its own inputs, acts and record `##search-steps-in-a-fragment`

The design, plan-execution and retrospective-intake skills each host the fragment
`path@agent-skills@fragments/record-search-steps.md`, per `design@agent-skills@shared-text-fragment`:
the commands and what each prints, the seed review and the rulings on its lists, the run of the
workflow and the reports sent back, the rule that nothing in the tree is edited while the search
runs, the outputs and how they are read, and the dispatch by hand. Each skill states, beside it, the
inputs of its occasion, the act each verdict's action names there, and what the occasion records of
the search. The two agents' descriptions state what the agent does and when it is dispatched, and no
step of the search.

The standing argument:

- **Each host applies the steps whole**, the rule of a fragment's host, and a session applies them
  at the moment the skill it loaded for its occasion reaches the search, so no pointer stands between
  the step and its act. The nearest rival, the steps in the searcher's description, loads them into
  every session, which lists every agent's description, whether or not it searches, the cost
  `design@agent-skills@context-cost-of-agent-text` counts.
- **The steps are no activity of their own**: the search has no artifact apart from its occasion's,
  so a skill of their own fails `design@agent-skills@one-skill-per-activity` and costs a session one
  more load at each occasion.

**Relies on:**

- `design@agent-skills@shared-text-fragment`
- `design@agent-skills@context-cost-of-agent-text`
- `design@agent-skills@one-skill-per-activity`

### The record search's saved workflow ships in the installed text, on the owner's take-in of its generic part `##search-workflow-ships-installed`

`goal@generic-tools-and-procedures-are-shipped` ships the generic part of a tool a target project
sets up once the owner takes it in. A design audit's 36 searchers ran as a workflow, and at the
intake of forty-seven retrospective files, which the commit "[intake] The forty-seven retrospective
analyses leave, every outcome carried out" closed, the owner took in the generic part of that
workflow. Under the
goal a part is taken in by the owner's choice, not because it is generic, so that take-in is a
premise of this head: a ruling of the owner that withdrew it would move the workflow out of the
installed text, into a `klarch-` workflow of this repository, the nearest rival.

### The session runs each command of `klarch worklist` itself, and reads what it prints `##the-session-runs-the-worklist-commands`

The session runs `klarch worklist --titles`, `--out` and `--verify` itself, from the project's root,
each into a directory of its own under one scratch directory, since `--titles` and `--out` refuse a
directory that holds anything. It reads what each prints: a refusal, exit 2, which names an argument
it repairs, or a report line the check cannot parse; the agent directories and the notices `--out`
prints on stdout alone, by `outln!` in `write` of `path@query@src/worklist/write.rs`, into no file,
which a design audit reads as `design@agent-skills@design-audit-checks-fit` asks; and the lines of a
failing check, each naming a report it sends back.

A saved workflow's script runs no command: the Workflow tool's authoring reference says a script has
"No filesystem or Node.js API access". So a command of the search runs in an agent or in the
session. In an agent, each command costs a fresh context the agent reads uncached, for an act whose
output the session reads either way, through the agent's return or from the command, as the commit
"[agent-skills, query, cli] The record search is run by the session, with one seed reviewer and a workflow of one step" measures with the script its message keeps: `rejected@agent-skills@worklist-commands-run-by-workflow-agents`.
The session pays a turn per command instead, each reading its context from the cache; a measurement
in which those turns cost a search more than the agents did reopens the decision. The check and the
sending back of the reports it fails recur at every search, the case
`goal@tasks-a-tool-does-better-are-the-tool-s` gives a tool where the tool does it at a lower cost;
the script reaches the check only through an agent, at the cost above, so the goal gives the script
no part of that loop: the session runs the check, and the script's run on the failing agents alone
is the sending back, per `design@agent-skills@failing-report-goes-back-to-its-searcher`.

### The session edits nothing in the tree from the record search's title listing to the check that passes `##session-edits-nothing-while-the-search-runs`

The fragment of the search's steps states it, per `design@agent-skills@search-steps-in-a-fragment`:
from `klarch worklist --titles` until `klarch worklist --verify` passes. The seed reviewer and the
searchers read the tree as they go, and the searcher's body tells it that nobody edits the
session's tree while it searches. A saved workflow runs in the background, where the session can
edit meanwhile, and an edit made then is read by some verdicts and missed by others; an edit made
between the seed review and the searchers is read by one and not the other.

The ground is a defect provable by reading, which `design@agent-skills@behaviour-additions-need-real-use`
admits without real use: no other text makes the searcher's premise true for a workflow. Under
`goal@only-needed-instructions` it is a case judgement does not handle from the text alone, since
nothing else tells the session the premise it must keep. The nearest rival, the searchers reading a
worktree at a commit, fails on the uncommitted draft of the work and the uncommitted entries a
search often reads.

**Relies on:**

- `design@agent-skills@behaviour-additions-need-real-use`

### A session that cannot run the record search's workflow dispatches one searcher per agent directory by hand, with the prompt the script builds, read from the script `##fallback-dispatch-line`

The fragment of the search's steps keeps one line for a session that cannot run the workflow: one
running inside an agent, one whose run the permission mode refuses, and one that holds no opt-in for
the Workflow tool, per `design@agent-skills@standing-authorization-is-a-workflow-opt-in`. That
session dispatches one `agent@knowledge-architect-record-searcher` per agent directory itself, each
with the prompt the script's function `briefs` builds for it, read from the script, as
`design@agent-skills@audit-axis-runs-a-workflow` has a session do for an audit axis. Every other step
of the search is the session's in either case.

The standing argument:

- **Each case is a state of the `claude` harness**, which `goal@serves-one-kind-of-project` asks
  every target project's agents to run under, and none is another harness, for which the goal asks
  nothing built. A general-purpose subagent holds no `Workflow` tool, measured once in Claude Code
  2.1.321, so a search run inside an agent dispatches by hand; the probe that takes it again is one
  general-purpose agent asked to list its tools. Whether a run needs a permission rule is
  `issue@agent-skills@whether-a-saved-workflow-run-needs-a-permission-rule`. A session to which
  a workflow is added after it started is no case: its harness lists a workflow added mid-session,
  as two sessions observed. In the session of the commit "[audit] Pass 4 of the agentic-workflow
  axis, run through the saved workflow: 36 findings confirmed, 23 causes repaired", a new workflow
  was listed right after its install; in the session of the commit "[agent-skills] The record
  search's saved workflow, `knowledge-architect-record-search`, with a `node` test of its flag
  builder", the harness listed `knowledge-architect-record-search` with its `meta` description
  after a `git cherry-pick` wrote the file into that session's checkout. The probe that takes it
  again is a session that runs the install of a workflow it did not start with, then reads the
  workflows its harness lists.
- **The line restates no prompt**, so it cannot drift from the script, which a line restating it
  would, as the premortem of the discussion that designed the workflow named; the prompt keeps the
  one home of `design@agent-skills@search-runs-a-saved-workflow`.

**Relies on:**

- `design@agent-skills@search-runs-a-saved-workflow`

### A standing authorization in the user's or the project's instructions is an opt-in for the Workflow tool `##standing-authorization-is-a-workflow-opt-in`

The opt-in is read in the Workflow tool's description, which counts as one "The user invoked a
skill or slash command whose instructions tell you to call Workflow": the skills that name the
record search's workflow are most often loaded by the session itself, which that sentence does not
cover. That a standing authorization in the user's or the project's instructions is an opt-in is
the session's reading of a description that quotes no sentence for it: that reading over the
reading that only an invocation the description names is an opt-in, no cost weighed, which no goal
ranks: the session's ranking. A session that holds none takes the by-hand line of
`design@agent-skills@fallback-dispatch-line`: that premise and the by-hand line over the setup
skill proposing a standing-authorization line for each adopting project's
`CLAUDE.md`, a rival that widens the work into the setup skill, which no goal ranks: the session's
ranking.

**Relies on:**

- `design@agent-skills@fallback-dispatch-line`

### The record search is an agent apart from the standing-state reviewer `##search-apart-from-the-standing-state-review`

The record searcher judges by relevance on purpose, and the standing-state reviewer reads every
tripwire and every deferred trigger by rule, per
`design@agent-skills@standing-state-review-before-every-merge`. The rival, the reviewer in a second
mode, puts both standards in one text, which lets a session apply the wrong one.

**Relies on:**

- `design@agent-skills@standing-state-review-before-every-merge`


### A record search reads the selection its seeds give, not the whole record `##search-reads-a-selection`

The record search reads the selection that `klarch worklist --out` computes from its seeds and its
pull-ins, the session's rulings on the seed review's list among them, per
`design@query@seeded-selection` and `design@agent-skills@seed-review`,
and gives no other entry a reading: an entry left out of the selection is read by the seed review
by its title alone. What a title does not show is left to the reviews, which get the left-out list
and label a finding on an entry in it "left out by the search", per
`design@agent-skills@verdicts-reach-the-conformance-review`. A choice of what to read by the work
needs a judgement that the work list exists to remove from the searchers: here `worklist` computes
the selection from the seeds and the pull-ins, so the one judgement left is the seed review's,
which reads every title against the work, and what it misses is counted by the reviewers' label.

It serves `goal@agents-work-without-drift`, which has what agents build stay within the recorded
design, at a cost that follows the work's scope. A search of the whole record costs the same
whatever the work: over the 45 searches the size measurement reports of the 49 searches this repository ran from 2026-11-10 to 2026-12-02 under the current verdict set,
which sets three aside as abnormal and names no fourth, a search read 1,127 entries and about 298,000
words on average, and one search of 2026-12 packed the record into 26 agents. The selection of each
search's seeds read 12 to 17% of the record's words over those searches and over the 16 searches of
thaum from 2026-11-03 that recorded an outcome. The selection over the whole record: the owner ranked
the rework that a later review's catch of a miss costs below the cost of reading the whole record at
every search, which no goal ranks. The owner reported that misses at a critical scale would be rarer
still than misses, most of them small mistakes with low impact. The scripts of these counts, each naming the corpus it reads, are in the message
of the commit "[agent-skills, query, model, check, testing, knowledge-architect, plans] The harvest of the scoped record search: the selection, the seed review, the principles and the `**Relies on:**` list recorded"; `klarch worklist --out` prints each search's selection against the
whole record, in entries and words, and labels "left out by the search" that recur on direction
changes in the review records reopen the decision. The nearest rival, the whole record at every
search, is `rejected@agent-skills@whole-record-search`.

The misses that ranking accepts are measured. Six of the eleven workflow files of this repository
of 2026-12-05 and 2026-12-06 that read a selection report eleven entries that bore on the work, lay
outside the selection and were not named by the seed review; a later review caught each, and one
forced a thread to be rebuilt. The issue entry that listed them is deleted by the commit "[review]
Repairs of the review of the branch", which holds it in its parent. Against them stands the size
`klarch worklist --out` prints: the search of the commit "[agent-skills, query, cli] The record
search is run by the session, with one seed reviewer and a workflow of one step" held 298 of the
record's 1,662 entries, which the whole record would grade at every design discussion and audit.
Two kinds of miss recur in those files: a title that states the rule of a head's first member or
its subject, not the member or the premise the work met; and a title or a re-entry point the
listing showed that the reviewer did not name.

**Relies on:**

- `design@query@seeded-selection`
- `design@agent-skills@seed-review`
- `design@agent-skills@verdicts-reach-the-conformance-review`

### Before the selection is computed, one seed reviewer reads every title of the record and names the seeds it doubts and the entries the search would miss `##seed-review`

At each occasion of the record search, before `klarch worklist --out`, the session dispatches one
`agent@knowledge-architect-seed-reviewer`, a point of view apart from the session's, since it
contests the seeds the session chose: the property that fixes the dispatch, per
`design@agent-skills@dispatch-fixed-only-on-a-step-property`. It reads the work, or, at an intake,
the clusters and the findings left alone of the received files, opening a received file only where
they leave a doubt, and the title
listing `klarch worklist --titles` writes, one file whatever its size: the planned files and the
Components the work touches; the seeds, numbered; the entries the selection holds, each with the
numbers of the seeds that select it, computed by the function `--out` calls, per
`design@query@seeded-selection`; and every other entry but the goals by its title, an issue with its
trigger and its re-entry point where it states one, and a tripwire with its firing clause, since a
title shows neither. It judges on that listing and opens no entry: a searcher reads each entry the
search selects, an issue up to its supplement, so an entry the reviewer opened would be read twice, and an entry whose title
leaves a doubt is named for a searcher to read. It returns the seeds it doubts, each with its reason
and the entries reached through that seed alone that still bear on the work; and the entries the
search would miss, each with what in the work meets it and whether the work changes it. It names
both because the two errors cost apart: an entry the search misses is met at a later review, after
the work, where it costs rework, while a seed the work neither rests on nor changes brings its
neighbours into the selection, and doubting it costs the session one ruling. At an intake the seeds
are the findings' own citations, which it doubts none of, and it reads the clusters rather than the
received files whole, since the files of one intake can be larger than the listing: the 47 files of
the intake that `issue@agent-skills@the-intake-s-search-lands-a-batch-s-whole-neighbourhood-on-one-session`
records held 46,922 words, and several of its searchers read them through an inventory of the
findings rather than whole. The session checks each
claim and rules, per `design@agent-skills@reviewer-additions-read-alone`. At the grounding of a
discussion that expects its full path the code-split scout runs before it, so that each thread a
signal opens is in the draft it reads; where the test sends work to the full path after the search,
the scout runs then, and each thread it opens gets a search of its own, per
`design@agent-skills@code-split-scout`.

A selection by citation misses a direction change on the same subject that no citation joins to the
seeds, and every reliance written as a bare pointer, which
`issue@agent-skills@pointers-written-bare-to-clear-a-finding-reach-no-check` shows exists: of the 34
independent direction changes that the 49 searches this repository ran from 2026-11-10 to 2026-12-02 under the current verdict set recorded
outside one intake, verified one by one, the selection of the session's seeds alone reached
19; of the 16 changes outside it under either of two classifications, 5 contradicted a general rule,
5 were seeds the session missed, 3 uncited reliances, and 3 a shared mechanism or a premise held in no
head, and the title showed the collision's subject in 8 of them, perhaps in 6 more. So the seed
review reads titles: a title states its rule, per `design@agent-skills@title-states-the-rule`, and a
head holds one decision, per `design@agent-skills@one-decision-per-head`; the owner reported that
titles hold fairly good information to carry a choice of what to read, better since heads hold one
decision each. The scripts of these counts are in the message of the commit "[agent-skills, query, model, check, testing, knowledge-architect, plans] The harvest of the scoped record search: the selection, the seed review, the principles and the `**Relies on:**` list recorded"; the counts
are re-taken by classifying the recorded direction changes of a later corpus of searches, never by a
replay of agents over past searches, per `design@agent-skills@synthetic-evidence-not-built`. The seed
review's recall is judged in real use, by the label "left out by the search" in the review records
and by the question of `design@agent-skills@retrospective-asks-about-missed-entries`.

One reviewer reads the whole listing. Each reviewer reads the work whole for its one judgement, so a
listing cut by search unit sends the same work to each of its reviewers, up to 17 in one search of
the corpus that commit measures: `rejected@agent-skills@title-listing-cut-by-search-unit`. The load of the one reviewer
is what `rejected@agent-skills@one-agent-reads-every-standing-entry` weighs, one agent's load
growing with the project: it reads titles and clauses, never an entry whole, and the reviewers that
read one whole listing peaked under 250,000 tokens of context, as the commit "[agent-skills, query, cli] The record search is run by the session, with one seed reviewer and a workflow of one step" measures
with the script its message keeps; a reviewer past that reopens the decision, and the entry stays
`live` for its own design, one agent reading every standing entry whole. The seed review and a pass
over the titles left outside the selection hold the same input, the work, the seeds and the titles,
and make the same judgement, whether an entry bears on the work, so one agent takes both. The nearest
rivals: the session's seeds alone, the selection that missed the 16 changes above; a reviewer given
the references the selection reaches and no title, which finds the titles it lacks by a search of
the record, and the session's seeds with no review, each losing the act verdicts that came through
the review's additions, which that commit counts; a listing that gives the entries the search reads
by their references alone, beside the titles of the rest, which saves about 19% of the listing's
words where keeping their titles saves about 6%, medians over 37 searches by the script the message
of the commit "[review] Repairs of the transcript review of the record search's branch" keeps, and
loses the entries a seed the session drops reached alone, since the reviewer names them by their
titles; and seeds computed from the planned files,
`rejected@query@path-derived-seeds`, whose aim the planned files given to the seed review carry.

**Relies on:**

- `design@agent-skills@title-states-the-rule`
- `design@agent-skills@one-decision-per-head`
- `design@agent-skills@dispatch-fixed-only-on-a-step-property`

### An entry the seed reviewer names is read alone, as a pull-in, and a seed only where the work changes it `##reviewer-additions-read-alone`

The session rules on the seed reviewer's list, per `design@agent-skills@seed-review`, after checking
its claims as it checks its own. An entry the reviewer names becomes a pull-in, read whole and alone,
with no entry that cites it or that it cites, as `design@query@seeded-selection` selects a pull-in;
the session makes it a seed only where the work changes it, since the entries that cite an entry the
work changes have to be read against the change. A doubted seed the session gave and drops leaves
the search, and each entry the reviewer names as reached through it alone and still bearing becomes
a pull-in. At a design audit a doubted seed that the plan document's section "What is already
decided" gives stays in the search, since `klarch worklist --seeds-from` takes it from the section
and the session edits nothing while the search runs, and is a gap of that section, sorted as the
audit's other gaps.

The neighbours of the reviewer's additions, read as seeds, cost each search a large share of its
selection for few act verdicts, as the commit "[agent-skills, query, cli] The record search is run by the session, with one seed reviewer and a workflow of one step" measures with the script its message
keeps over the design searches and the design audits it names: `rejected@agent-skills@reviewer-additions-as-seeds`.
Read alone, an addition loses the act verdicts that came through its neighbours alone: the session
ranked their rework below the reading of every neighbour, which no goal ranks. A review's label "left out by the search" on an
entry that cites an addition, recurring, reopens the ranking.

**Relies on:**

- `design@agent-skills@seed-review`
- `design@query@seeded-selection`

### Goal agents grade every goal, beside the session's own reading of the goals its grounding names `##searcher-grades-goals`

Every goal is graded once, by a goal agent that reads it whole, per `design@query@goal-context-once`,
and each verdict names the subjects of the work it is against, so a goal that constrains a thread is
named with that thread. A cluster agent holds the goals that bind its entries by their title lines,
and reads a goal whole before a verdict rests on it. The session still reads the goals itself: at
the design skill's grounding, the root's goals home, and at the intake, the goal each finding
serves or threatens. Both readings stay: the owner reported seeing design sessions miss a goal
twice, although the goals homes were small enough to be read whole. How a session misses a goal it
is told to read is not established. The nearest rival, the session's reading alone, is the reading
those sessions had. The cost is the goal agents' reading, each goal once, and a title line per goal
in each cluster agent it binds; `klarch worklist --out` re-takes it, printing each agent's load, and
title lines that make a large part of a cluster agent's load reopen the cost.

**Relies on:**

- `design@query@goal-context-once`

### The searcher gives each entry one verdict its register admits and an action its verdict admits, each verdict routing an act `##verdict-report`

The verdicts a register admits:

| register | verdicts |
| --- | --- |
| `goal`, `principle`, `design`, a register the project declares | `constrains`, `conflicts`, `unrelated` |
| `rejected` | `brings-back`, `constrains`, `unrelated` |
| `issue` | `closes`, `touches`, `worsens`, `depends-on`, `trigger-met`, `constrains`, `unrelated` |
| `tripwire` | `fires`, `constrains`, `unrelated` |

The actions a verdict admits: `respect` or `none` for `constrains`, `touches` and `worsens`;
`goal-setting` for `conflicts` on a goal, since a goal changes only there, and `check-reversal` on
any other entry; `new-argument-needed` for `brings-back`; `close-with-the-work` for `closes`;
`rule-before-work` for `depends-on`, `trigger-met` and `fires`; `none` for `unrelated`.
`trigger-met` is an issue whose deferred trigger, or whose re-entry point if it is of kind `design`,
the work meets. `against` names the subjects of the work the verdict is against, or `-` on
`unrelated`, and on `constrains` with the action `none`. Each line carries a quotation, per
`design@agent-skills@every-verdict-quotes-its-entry`, and a reason of one line. An entry that is or
cites a seed is never `unrelated`, per `design@agent-skills@a-seed-and-its-citers-are-never-unrelated`. The
report closes with `## Decided` and `## Met outside the task`.
`klarch worklist --verify` checks what a command can, per
`design@query@worklist-writes-and-verifies-the-reports`; the session acts on each verdict by its
action, per `design@agent-skills@session-acts-on-the-verdicts`.

The search runs in agents, per `design@agent-skills@dispatch-fixed-only-on-a-step-property`, and the
session acts on what they bring back. It can do so without doing the work again only on a report
that names what the agent considered and carries the evidence each conclusion rests on: the searcher
checks its conclusions as the session checks its own claims, and the command checks the quotation,
the sets and the coverage, so that a verdict carries its evidence and the session need not read the
entry to act on it. A verdict exists only where it routes an act, the action it admits: in the
design discussion of the spec on the `rejected` register, which left with the commit "[harvest] The
rejected register's harvest and the repairs of its review; the spec leaves", the standing-entry
searchers graded a doubt anyway, unasked, in 12 of the 41 entries they returned, each wording it
differently, and a numeric scale would route no act. Every entry an agent is given takes a line,
`unrelated` included, so that the coverage check tells an entry left without a verdict, the form
that names what the agent considered. The nearest rival, grades of how closely an entry bears whose
entries the session reads whole, is `rejected@agent-skills@relevance-grades-read-by-the-session`.
What a search still misses, its checks holding nothing of its judgement, is the question of
`issue@agent-skills@a-record-search-misses-what-is-added-after-it`.


**Relies on:**

- `design@agent-skills@dispatch-fixed-only-on-a-step-property`
- `design@query@worklist-writes-and-verifies-the-reports`

### A seed and an entry that cites one are never `unrelated`, so each takes a generated line `##a-seed-and-its-citers-are-never-unrelated`

An entry that is a seed, or cites one, is never given `unrelated`: where nothing in the work meets
it, it is `constrains`, action `none`, `against: -`, its reason naming the seed, and
`klarch worklist --verify` refuses `unrelated` on it, per
`design@query@worklist-writes-and-verifies-the-reports`. So its line enters the lines
`klarch worklist --verify` writes, per `design@query@occasion-shaped-output`, while an `unrelated`
verdict enters none:

- at the design grounding, `generated-lines.md`, which the commit message carries on the bounded
  path, and which the plan document commits as `search/discussion-<n>.txt` on
  the full path, its `deliberation.md` giving the outcome of each such verdict as an argument, per `design@agent-skills@search-record-kept-per-occasion`;
- at the design audit, `fit-lines.md`, which the audit's commit message carries and the audit's
  commit copies as `search/design-audit-<n>.txt`, per `design@agent-skills@design-audit-checks-fit`;
- at an intake, `generated-lines.md`, which the session reads; a line `against: -` names no cluster
  and no finding, so no analysis carries it.

The search runs in agents, per `design@agent-skills@dispatch-fixed-only-on-a-step-property`, and the
session acts on what a dispatched agent brings back, which it can do without doing the work again
only where the report names what the agent considered. A seed is an entry the session named, on its own reading or on
the seed review's list, as one the work rests on or may change, per `design@agent-skills@seeds-name-decisions`,
so an `unrelated` verdict on it would contradict that naming with no line to show it: as
`constrains`, action `none`, the line tells the session that the work meets nothing in the seed, and
the session keeps the seed or drops it. An entry that cites a seed claims a revisit when the seed
changes, per `design@agent-skills@a-reference-claims-a-revisit`, so a judgement that the work meets
nothing in it is a claim the occasion's record shows only as such a line. The nearest rival, a seed
and its citers graded like any other entry, leaves that judgement in the verdict lines of the
searcher's report alone, which the session does not read, since it reads the verdict files and the
generated lines. Its cost is a line per citer of every seed: the design grounding and the design
audit seed no goal, which many entries cite, per `design@agent-skills@seeds-name-decisions`, while
the intake seeds the goals and the design heads its findings name.

**Relies on:**

- `design@query@occasion-shaped-output`
- `design@agent-skills@seeds-name-decisions`
- `design@agent-skills@dispatch-fixed-only-on-a-step-property`
- `design@agent-skills@a-reference-claims-a-revisit`

### A verdict states the searcher's conclusion, never a condition, and what only the owner answers goes in its `owner-question` `##verdict-states-a-conclusion`

The searcher reads whole a goal or an entry before a verdict rests on it, resolves every doubt the
work and the record answer, and states its conclusion; what `primer@question-authority` reserves to
the owner goes in the line's `owner-question`, with the readings and what each changes in the work.

The search runs in agents, per `design@agent-skills@dispatch-fixed-only-on-a-step-property`, so the
session acts on a dispatched conclusion. A doubt that names nothing gives the session nothing to act
by, `rejected@agent-skills@may-bear-on-a-doubt-naming-nothing`. A conditional verdict, a field
naming the reading it rests on, loses to parity of reading: an agent given a reading on par with the
main session's reaches conclusions similar to its own with no condition, the main session's one
advantage being that it can ask the owner, which `owner-question` carries.

**Relies on:**

- `design@agent-skills@dispatch-fixed-only-on-a-step-property`

### Every verdict line quotes the entry's own text, an `unrelated` line included `##every-verdict-quotes-its-entry`

Every line, `unrelated` included, quotes the entry's own text verbatim, at least the number of words
`QUOTE_WORDS` sets in `path@query@src/worklist/format.rs` or the whole of a shorter text: for an `unrelated`
entry, the sentence that shows its subject, which the reason contrasts with the work.
`klarch worklist --verify` checks the quotation, per `design@query@worklist-writes-and-verifies-the-reports`.

The search runs in agents, per `design@agent-skills@dispatch-fixed-only-on-a-step-property`, and the
session acts on what a dispatched agent brings back, which it can do without doing the work again
only where each conclusion carries the evidence it rests on: an `unrelated` verdict is such a
conclusion, and its quotation is the evidence a command checks. The nearest rival, an `unrelated`
line with a reason alone, is a paraphrase no command checks. What the quotation does not hold of the
searcher's judgement is a question of
`issue@agent-skills@a-record-search-misses-what-is-added-after-it`.

**Relies on:**

- `design@agent-skills@dispatch-fixed-only-on-a-step-property`
- `design@query@worklist-writes-and-verifies-the-reports`

### The session acts on each verdict by its action after its independent verification, which it makes itself or hands to an agent it dispatches, and reads an entry whole only where it reasons over it `##session-acts-on-the-verdicts`

Once `klarch worklist --verify` passes on every report, the session reads the verdict files, or hands
them to agents it dispatches, at its judgement: in each it reads every act verdict with its entry's
text, which the file gives whole, and checks each light verdict's line, its quotation and its
reason, against the shapes it holds, running `show` on a line that looks like a downgrade. It acts
on each verdict other than `unrelated` by its action, after the verdict's independent verification,
per `design@agent-skills@at-least-one-independent-verification`, which the session makes as it
checks its own claims or hands to an agent it dispatches; reads whole, with `show`, an entry it must
reason over itself that its file does not give whole; puts each `owner-question` to the owner as
`primer@question-authority` says; and carries each item of `closing-sections.md`, every report's
`## Decided` and `## Met outside the task`, into its own sections. The two parts of a verdict file
are `design@query@verdicts-split-by-action`'s, and `closing-sections.md` is
`design@query@closing-sections-file`'s. The steps of the search state
these acts, per `design@agent-skills@search-steps-in-a-fragment`, and the act each action names at an occasion is stated by the skill that
dispatches the search there, and what the occasion keeps of the search is
`design@agent-skills@search-record-kept-per-occasion`.

The reading is the searchers', per `design@agent-skills@dispatch-fixed-only-on-a-step-property`, and
the acts are the session's. A verdict carries its quotation, which the command checks, so the
evidence an act rests on is in the line; the session reads an entry whole where it must reason over
the entry itself, since there the line does not carry what it needs. An act verdict is one the
session must reason over to act on, a `check-reversal` among them, so its entry comes whole; a light
verdict asks the work only to keep within the sentence it quotes, and its line keeps the searcher's
reason, per `design@query@light-line-keeps-its-reason`. The nearest rival, the session reading whole
the entries graded as bearing, lost to the size of that reading:
`rejected@agent-skills@relevance-grades-read-by-the-session`. The verification stays the session's,
or that of an agent the session chooses to dispatch, and no fixed step of the workflow makes it:
`rejected@agent-skills@verdicts-verified-in-the-workflow`. A verdict the session misjudges has a
reader at the plan document's review and at the merge, per
`design@agent-skills@verdicts-reach-the-conformance-review`.

**Relies on:**

- `design@agent-skills@at-least-one-independent-verification`
- `design@query@light-line-keeps-its-reason`
- `design@agent-skills@dispatch-fixed-only-on-a-step-property`

### Each occasion of the record search keeps, of its output, the generated lines alone, in the record that occasion already writes `##search-record-kept-per-occasion`

Where the occasion's record goes:

- at the design grounding on the full path, the plan document commits `generated-lines.md` as its
  `search/discussion-<n>.txt`, the line of each entry given a verdict other than `unrelated`; its
  `deliberation.md` gives the outcome of each such verdict as an argument of the round after the
  search, where the design skill states it, and its "What is already decided" links that file. The
  outcome is not written a second time in the `README.md`, which every agent of every slice's audit
  reads as its work and none of them acts on, while the design-conformance reviewer, which checks
  each outcome against its verdict, reads `deliberation.md`;
- on the bounded path, the commit message carries the lines of
  `generated-lines.md`;
- at a design audit, the record `design@agent-skills@design-audit-checks-fit` gives, `fit-lines.md`;
- at an intake, the analysis that holds a cluster of findings carries the generated line of each
  entry given a verdict against it.

How a plan document commits the lines is `design@agent-skills@plan-commits-the-generated-lines`.

The lines are what the occasion's later readers read. The design-conformance reviewer reads, at a
plan document's review and at the merge, the lines of its `search/discussion-<n>.txt` files or of the commit
message, and runs `show` on each line whose verdict is not `constrains` or `unrelated`, since the
verdict files sit in a scratch space that may be gone by then, per
`design@agent-skills@verdicts-reach-the-conformance-review`; and the searcher's judgement that the
work meets nothing in a seed, or in an entry that cites one, shows only as such a line, per
`design@agent-skills@a-seed-and-its-citers-are-never-unrelated`. The nearest rival, the whole output
kept, holds the searchers' quotations, which go stale as the record changes, at many times the size
of the lines, while the outcome the occasion records carries every reason that changed something:
`rejected@agent-skills@search-output-committed-whole`.

**Relies on:**

- `design@agent-skills@verdicts-reach-the-conformance-review`
- `design@agent-skills@a-seed-and-its-citers-are-never-unrelated`

### A plan document commits, of a record search's output, the generated lines alone, as a `.txt` file `##plan-commits-the-generated-lines`

Of what `klarch worklist` writes, a plan document commits the generated lines alone, each as a `.txt`
file of its `search/` named by its occasion and numbered, as `design@model@plan-document-directory`
says, per `design@agent-skills@search-record-kept-per-occasion` and
`design@agent-skills@design-audit-checks-fit`, which the walk never parses, per
`design@model@a-harvested-slice-is-frozen`, so they never break as the record changes. The verdict files, `shown.md`,
`gaps.md`, the agent directories and the searchers' working files stay in the session's scratch
space, per `design@agent-skills@agents-write-in-scratch`: the searchers' reasons are not kept, since
a reason that changed something is carried by the outcome the plan document records, and a report's
quotations go stale as the record changes. The rival, committing the whole output, is
`rejected@agent-skills@search-output-committed-whole`.

**Relies on:**

- `design@agent-skills@search-record-kept-per-occasion`
- `design@model@a-harvested-slice-is-frozen`

### The design skill's record search runs once the shapes settle `##search-runs-once-the-shapes-settle`

Loop step 1 of the installed design skill grounds a discussion: the session re-reads
`primer@verify-before-relying` whole, reads the homes the step names and greps the record, drafts
the shapes, the owner's proposal if one was made and its own, and challenges each, before the first
round. The search runs once the shapes settle, a moment the session judges with
no count of rounds, within the bound `design@agent-skills@no-thread-closes-before-the-search` sets,
and the grounding is complete only once it has run; each round before it states the grounding it
rests on and that the search has not run. The classification after the search still decides the
path, per `design@agent-skills@bounded-path-in-design`. The findings revise the draft that is the
search's work, per `design@agent-skills@search-reads-the-draft`; the premortem and the convergence
follow. No thread closes before the search, per `design@agent-skills@no-thread-closes-before-the-search`. A thread that opens after the search on a subject its work did not cover
gets a search of its own, with the draft extended by that thread as the work and the thread as its
subject, per `design@agent-skills@record-searched-before-the-work`: that search grades every entry
of its own selection against the thread, those the first search read included, never a pass over
what changed since the first rounds, per `rejected@agent-skills@delta-search-at-convergence`.

The argument: the search's work is a draft of the shapes, per
`design@agent-skills@search-reads-the-draft`, so it is most precise once the shapes stop moving. In the discussion
that designed the development skill and the component skill, the owner reported that the scope
shifted and expanded at least twice before the search; the search then graded the record against the
seventeen shapes drafted by then, and a search at the first challenge would have needed one more
search for each new subject. A thread's own search costs its selection, a share of the record's
words that `klarch worklist --out` prints, per `design@agent-skills@search-reads-a-selection`, so the search once
the shapes settle reads the draft that holds most subjects, and a thread opened later pays for its
own selection alone; a selection that grows near the whole record reads this argument again. A
search after the first rounds allows a freer discussion of the design, which the record then
confronts, a practice that may become the usual one. The cost, proposals that reach the owner before the search, strains
`goal@design-with-agents-as-counterparts`, under which the owner meets each
proposal with its grounding established; each round's statement of its
grounding, and the bound on closures, keep it to proposals no ruling rests on yet.

The rivals: the search at the first challenge,
`rejected@agent-skills@search-after-the-first-challenge`, whose verdicts go stale when the scope
widens after it; a search before the challenge and another after it,
`rejected@agent-skills@search-before-and-after-the-challenge`; and a design-conformance reviewer
dispatched at the checkpoint, `rejected@agent-skills@conformance-reader-at-the-checkpoint`.

**Relies on:**

- `design@agent-skills@no-thread-closes-before-the-search`
- `design@agent-skills@search-reads-the-draft`
- `design@agent-skills@search-reads-a-selection`

### The design skill's record search reads, as its work, the draft of the document that will carry the deliberation `##search-reads-the-draft`

The work of the search of `design@agent-skills@search-runs-once-the-shapes-settle` is the draft of
the document that will carry the deliberation, in the form of the path the session expects: on the
full path the draft of the spec, which the planning skill writes, per
`design@agent-skills@design-hands-off-to-planning`, whose threads and arguments the assembly then
writes into the plan document's `deliberation.md`, per `design@agent-skills@discussion-record-apart`;
on the bounded path the draft of the commit message, which the design skill writes, holding what
the planning skill's draft holds and not the arguments, per
`rejected@agent-skills@deliberation-in-the-searched-document`; the full record is written into the
commit message after the search. Each thread is a subject of the work. The
draft is never read as the discussion's state, and the plan document is never assembled from it, per
`design@agent-skills@ledger-from-transcript`.

The argument: a searcher gives `brings-back` against a shape, and a question alone gives it none,
`rejected@agent-skills@search-work-is-the-question`. The draft is written anyway, the plan
document's or the commit message's, so a work statement written apart for the search is a second
copy of the design, which `primer@where-knowledge-goes` refuses:
`rejected@agent-skills@work-statement-written-for-the-search`. The discussion's transcript as the
work costs more than the reading it adds:
`rejected@agent-skills@search-work-carries-the-deliberation`.

### No thread of a design discussion closes before its record search has run `##no-thread-closes-before-the-search`

The installed design skill closes no thread, in any closed state and by the owner's word or the
session's, before the search of loop step 1 has run: a word of the owner that would close one leaves
it `presumed-settled`, and a closure on the argument waits. Once the search has run, each thread held
only for it closes on the word already given, with no second question, and convergence can be
proposed. An entry the search returns on a held thread is routed as `primer@owner-word-premise` and
`primer@question-authority` route it, with no rule of the design skill's own: a word on a reading or
a fact gives way to its source, a ruling on intent whose premise the entry defeats is a
contradiction put to the owner, a pick at a fork changes only in the weak form, where the entry ranks
the shapes, and an entry that defeats nothing lets the thread close on the word given.

The argument: a reading of the record that comes after the owner has ruled reads rulings already
given, as in the discussion that first decided a search of the design entries at grounding, where the
owner ruled 7 of 8 threads one by one before any checkpoint table was shown; and a ruling given
before the record was read rests on premises nobody checked against it.
In the discussion that designed the development skill and the component skill,
threads closed before the search, six or seven by its two counts; none was defeated, but the owner
approved one while restating premises a recorded issue already held. Holding every closure until the
search keeps that cost out, since no ruling precedes the record. It serves
`goal@the-owner-s-word-is-verified`, since an early word of the owner is checked
against the record before anything rests on it, and `goal@design-with-agents-as-counterparts`,
since every proposal is grounded in the record and challenged before it is built. Its nearest rival
is a search after a few rounds, during which, the session assumed, threads close, which carries
that cost.

### The design grounding and the design audit seed the record search with the decisions the work rests on or may change, never a goal `##seeds-name-decisions`

The seeds decide what the search reads: the selection is their neighbourhood, per
`design@query@seeded-selection`, and the seed review names the seeds it doubts and the entries
they miss, per `design@agent-skills@seed-review`. The design skill's grounding seeds the search with the decisions read so far that the problem and
the drafted shapes rest on or may change. The design audit of a slice or a spec seeds it with
`--seeds-from` its spec, `design@query@seeds-from-the-plan-s-decided-section`: the design entries
and the declared-register entries the spec's section "What is already decided" cites, for a slice
its own spec and not the milestone document. Neither seeds a goal. An entry that is or
cites a seed is never `unrelated`, per `design@agent-skills@a-seed-and-its-citers-are-never-unrelated`, so each entry citing a
seed takes a line among the generated lines and the outcomes its occasion records. A goal is such a
seed, cited by many entries: it is graded by a goal agent and reaches every cluster agent it binds by
its title line already, per `design@query@goal-context-once`, and the session reads the root's goals
home, which its grounding names. In the search that grounded the discussion that made this decision, 29 of the
137 entries graded `may-bear` alone carried the mark of one goal seed, as the message of the commit
"[harvest] The graded entries' assembly, `klarch id`, the narrower grounding and the retrospective's
new question recorded" states; the lines a goal seed forces under the verdicts are re-taken over a
search's work list run with one, by
`grep -h 'cites seed:' <dir>/agent-*/report.md | grep -c 'cites seed: [^|]*goal@'`. A milestone's
whole list of decisions as seeds did the same at a slice's audit, since the slice rests on the
decisions its own spec names, not on those another slice built:
`rejected@agent-skills@slice-audit-seeded-by-the-milestone`. The intake's seeds, the design
heads and goals its received findings name, are the findings' own citations, and stay, so `worklist`
takes a goal as a seed, and a principle too. Neither is expanded: no entry is selected because it
cites a goal or a principle, per `design@query@seeded-selection`, since a goal is graded whole by the
goal agents at every search and a principle in scope by the principle agents, and both are cited by
many entries. The design this decision did not keep: `rejected@agent-skills@goal-seeds`.

**Relies on:**

- `design@agent-skills@a-seed-and-its-citers-are-never-unrelated`
- `design@query@goal-context-once`
- `design@query@seeded-selection`

### The record search runs where design is discussed, before the work `##record-searched-before-the-work`

The installed design skill dispatches the search at its loop step 1, once the shapes settle and
before any thread closes, as `design@agent-skills@search-runs-once-the-shapes-settle` and
`design@agent-skills@no-thread-closes-before-the-search` order it, with
the draft as the work, the threads as its subjects and seeds as `design@agent-skills@seeds-name-decisions` says, for a design question and for bounded work alike, the class stated only after it,
per `design@agent-skills@bounded-path-in-design`, and again for a thread that opens on a subject the
first work did not cover, with the draft extended by that thread as the work and the thread as its
subject: that search grades every entry of its selection against the thread, those the first search
read included, since the first search judged them against the first draft, so an entry that bears
only on the new subject may stand `unrelated` there, the miss four instances of
`issue@agent-skills@a-record-search-misses-what-is-added-after-it` record. No verdict of the first
search stands for the second. The plan-document review of `design@agent-skills@plan-read-against-the-record` stays
the backstop. The installed plan-execution skill dispatches it at the design audit of a milestone slice,
point 2 of `skill@knowledge-architect-plan-execution@working-a-slice`, with the milestone's `README.md`
and the slice's `README.md` as the work and no other file, never a `deliberation.md`, per
`design@agent-skills@discussion-record-apart`, `slice-audit` as its subject, the seeds of the slice's
`README.md`, and `--since` the commit that last changed the slice's `README.md`, and at the design
audit of a spec where one runs, with the spec's `README.md` as the work and the seeds, and
`spec-audit` as its subject, and acts on its verdicts as
`design@agent-skills@design-audit-checks-fit` says. The standing entries the slice's audit
lists, and why the slice's grounding reads none, are
`design@agent-skills@standing-entries-read-at-the-slice-audit`. The retrospective intake sends it at its
grounding, with the received files as the work and each cluster of findings, or lone finding, as a
subject, and again for a proposed fix on a subject the files
did not raise, with the fix as the work, before its outcome is decided or put to the owner. Other work that
does not go through the design skill sends no search, per
`design@agent-skills@no-search-before-other-work`.

The occasions are those where design is discussed, so that an entry the work bears on costs a
ruling before the work rather than rework after it, per
`goal@agents-work-without-drift`. A search at grounding puts the record in view
before any ruling, since no thread closes before it runs, and reads the draft that the shapes have
settled into, which a reviewer dispatched at the checkpoint would read again,
`rejected@agent-skills@conformance-reader-at-the-checkpoint`. The evidence is real use, per `design@agent-skills@behaviour-additions-need-real-use`:

- for the design entries, the owner reported them missed in part many times, and in one case the
  owner approved a proposal contradicting a head the session had not read, caught only at the
  plan-document review; and an intake of thirteen received files analysed a finding about naming a
  skill not yet created and missed the exception of
  `design@agent-skills@plain-text-exceptions` for an entry or a skill a record of a deliberation
  is still to create, which decides that case, and the owner recalled the
  head while ruling.

The nearest rival, the session's own reading of the record, is the reading those sessions had, and
the searcher is its capability form, per `design@agent-skills@capabilities-not-structure`. The
search runs at least at a design discussion's grounding and at the
audits of a plan's steps, the main moments design is discussed, per `goal@agents-work-without-drift`. It reads a selection, per
`design@agent-skills@search-reads-a-selection`, whose misses are left to the reviews that read the
left-out list, and are counted by their label.

At the design audit the search reads every kind of entry, as at every other occasion: its unit is
the cluster of `design@query@cluster-rooted-at-a-subject`, under which a standing entry is judged
beside the heads it cites, so the audit's reading of the design entries is no instruction about how
an agent behaves, the kind `design@agent-skills@behaviour-additions-need-real-use` admits only on a
miss seen in real use. The misses of a search are in its judgement, not in when it runs: two pieces
of work on one day met, only at their review before the merge, five standing entries the search
before the work had not returned, `issue@model@a-span-with-an-empty-head-is-malformed-against-its-head`,
the issue on a premortem criterion listed among a plan document's defaults, closed when the owner's
rulings on criteria left the workflow,
`issue@check@a-plain-hash-item-name-is-read-by-nothing`, the tripwire on a ruling lost at assembly that
the commit "[plans] The spec of the graded entries' assembly and of `klarch id` leaves: its work has landed, and every default is ruled" removed, and the tripwire on attributions that the commit "[tripwires] Three
tripwires leave, their horizons passed unfired" removed, and each was recorded days before its
search ran, dated with `git log -S"##<slug>"` and `--diff-filter=A`. Each of those searches read the
whole record and still missed its entry, and in another a searcher graded `unrelated` the head that
then decided a question of the work, so the misses lie in the judgement, which the selection of
`design@agent-skills@search-reads-a-selection` leaves to the reviews that read the left-out list. The
work list and its check take
the grouping of the entries and the checks a report can be given from the agents, and `issue@agent-skills@a-record-search-misses-what-is-added-after-it` holds
what judgement still misses. The designs this decision did not keep:
`rejected@agent-skills@conformance-reader-at-the-checkpoint` and
`rejected@agent-skills@delta-search-at-convergence`.


**Relies on:**

- `design@agent-skills@behaviour-additions-need-real-use`
- `design@query@cluster-rooted-at-a-subject`
- `design@agent-skills@no-thread-closes-before-the-search`

### A slice's design audit lists every standing entry its code bears on, and the slice's grounding reads none `##standing-entries-read-at-the-slice-audit`

The audit lists as a gap every standing entry the slice's code bears on: a tripwire whose firing condition, or a deferred trigger, the
planned code meets, and an issue of any kind the slice's code touches, closes, makes worse or
depends on. A cause of the milestone document's premortem whose firing condition the planned code
meets is listed with them: it enters a tripwires home only at the harvest, if the standard admits
it, so the search cannot return it, and the audit reads it in the milestone document. The slice's
grounding, point 1 of `skill@knowledge-architect-plan-execution@working-a-slice`, reads no issues and no
tripwires, since the audit's search reads those its selection holds, and its seed review reads, in
every anchor, the trigger and the re-entry point of every other issue and the firing clause of every
other tripwire, and names each the work meets, per `design@agent-skills@seed-review`.

It serves `goal@agents-work-without-drift`: a standing entry the slice's code meets costs a
ruling before the work rather than rework after it, as the search before the work does for
the design entries, per `design@agent-skills@record-searched-before-the-work`. The evidence is real
use, per `design@agent-skills@behaviour-additions-need-real-use`:

- in thaum the standing-state reviewer found, after the work, issues the
  changes bore on and tripwires that had fired, especially in the slices of large milestones, and
  the repairs and decisions this forced could have been taken before the design and the
  implementation. The owner's account is that the reviewer too often finds, after the work, issues
  the changes bear on or tripwires that fired and bear on the design, especially on large work
  within big milestones in thaum. The audit reads every issue kind because those late findings
  included issues the changes touched, not only fired tripwires. The slices of thaum whose reviews
  found such entries had their audits before the installed planning skill told an audit to read the
  tripwires and the deferred issues, and the reviews of the two slices audited after it found no
  entry missed. The owner reported the work before 0.2.0 not that different from the work just
  before the change, so the evidence stands; a stream of audits that read the standing entries and
  miss none would weaken it.

**Relies on:**

- `design@agent-skills@record-searched-before-the-work`
- `design@agent-skills@seed-review`

### Work other than a design discussion, a plan's design audit and a retrospective intake sends no record search `##no-search-before-other-work`

Work other than the occasions of `design@agent-skills@record-searched-before-the-work` sends no
search: the standing-state review reads its deferred triggers, per
`design@agent-skills@standing-state-review-before-every-merge`, which that search adds to and never
replaces. A search before every other piece of work stays parked: its one host would be
the primer, which holds only what every session needs, per `design@agent-skills@primer-limit`, the
evidence for it is one instance, and a line sending every session to search before any work is a
conformance rule. In thaum, a move of the pinned checker met the trigger of a deferred issue that
named that move, and the session read it at no step. A session about to change code reads the record of that code instead, a
reading narrower than the search, which the owner's instances in thaum and rootpoint admitted, per
`design@agent-skills@code-change-reads-its-record`.

**Relies on:**

- `design@agent-skills@record-searched-before-the-work`
- `design@agent-skills@primer-limit`
- `design@agent-skills@standing-state-review-before-every-merge`

### A design audit checks that its spec still fits the record and the code, a `constrains` verdict a fit and every other verdict but `unrelated` a gap `##design-audit-checks-fit`

The design audit of a milestone slice, and of a spec where one runs, asks whether the spec still
fits the record and the code as they stand, and fixes the spec where it does not; it does not design
the work again. The search's check writes `gaps.md`, every verdict other than `constrains` and
`unrelated` with its entry's text, and `fit-lines.md`, the generated lines under the spec's citation.
A `constrains` verdict is a fit, which the audit records and does not read again; every other verdict
but `unrelated` is a gap, which the session reads in `gaps.md` and sorts into the plan-execution skill's
sorts, applying in place the gaps the spec's decisions already answer; `fit-lines.md` is the audit's
record, in its commit message, and copied in the same commit as `search/design-audit-<n>.txt`, `<n>`
the audit's number, beside the
audited `README.md`, so the record of the audit stays in the plan document while it exists. The
audit also runs `agent@knowledge-architect-code-split-scout` with the slice's or the spec's
`README.md` as its work, and reads the notices of the search's own `klarch worklist` run as the
record side at planning reads them, per `design@agent-skills@code-split-scout` and
`design@agent-skills@splits-planned-before-work`. Each split either finds that the planned steps do not
take is a gap like any other, sorted by the same sorts and listed with the other gaps in the
audit's commit message: a split the decided design implies is applied in place, as a step before the
work, and any other goes to the owner or to a design session, as the sorts say. The audit designs no
split of its own, as it designs no other part of the work.

The audit runs before every slice, point 2 of `skill@knowledge-architect-plan-execution@working-a-slice`,
so its cost recurs at each slice: the session spends its context on the gaps, the part of the audit
that may need a decision, while the reading of the record is the searchers', per
`design@agent-skills@dispatch-fixed-only-on-a-step-property`. A fit needs no act, since a
`constrains` verdict asks the work only to keep within the sentence it quotes, which the spec
already decided. The nearest rival, the audit's whole reading of the verdicts and of the entries
they name, re-reads at every slice what the spec's design session already weighed, the cost
`rejected@agent-skills@relevance-grades-read-by-the-session` records. The scout and the notice run
again at each audit, since the code and the record move between slices and between a spec's writing
and its work, so a split the plan's discussion could not see is found before the work that needs it.
The lines the audit's message owes per entry are written by the command, per
`design@query@occasion-shaped-output`.


**Relies on:**

- `design@agent-skills@dispatch-fixed-only-on-a-step-property`
- `design@agent-skills@splits-planned-before-work`
